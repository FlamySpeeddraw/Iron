use super::{Instance, ModelComponent};
use crate::{EngineError, EngineResult, FrustumCuller, Matrix4, Vector3};
use iron_math::BoundingSphere;
use std::sync::Arc;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ScenePreparationStats {
    pub models: usize,
    pub parallel_models: usize,
    pub parallel_transforms: usize,
    pub cpu_culled: usize,
    pub occluded: usize,
}

pub(super) enum Input {
    Instance(Instance),
    Model(ModelComponent, Matrix4),
}
#[derive(Clone, Copy)]
pub(super) struct Packed {
    mesh: usize,
    data: [[f32; 4]; 6],
    visible: bool,
}
fn same_template(a: &Instance, b: &Instance) -> bool {
    let key = |instance: &Instance| {
        let m = instance.material;
        let [r, g, b] = m.albedo;
        [
            instance.scale,
            instance.yaw,
            r,
            g,
            b,
            m.metallic,
            m.roughness,
            m.emission,
        ]
        .map(f32::to_bits)
    };
    a.mesh == b.mesh && key(a) == key(b)
}

#[inline]
fn pack(input: Input, meshes: &[[f32; 4]], culler: Option<&FrustumCuller>) -> EngineResult<Packed> {
    let (model, position, scale, axes) = match input {
        Input::Instance(instance) => {
            let (sin, cos) = instance.yaw.sin_cos();
            let scale = instance.scale;
            (
                ModelComponent::new(instance.mesh, instance.material),
                instance.position,
                scale,
                [
                    [scale * cos, 0., -scale * sin, 0.],
                    [0., scale, 0., 0.],
                    [scale * sin, 0., scale * cos, 0.],
                ],
            )
        }
        Input::Model(model, world) => {
            let [a, b, c] = [world.x_axis.xyz(), world.y_axis.xyz(), world.z_axis.xyz()];
            let determinant = a.dot(b.cross(c));
            if !determinant.is_finite() || determinant == 0. {
                return Err(EngineError("Singular model transform".into()));
            }
            let bound = [a, b, c]
                .into_iter()
                .map(|axis| axis.dot(a).abs() + axis.dot(b).abs() + axis.dot(c).abs())
                .fold(0.0_f32, f32::max)
                .sqrt();
            (
                model,
                world.w_axis.xyz().to_array(),
                bound,
                [
                    world.x_axis.to_array(),
                    world.y_axis.to_array(),
                    world.z_axis.to_array(),
                ],
            )
        }
    };
    let m = model.material;
    if scale <= 0.
        || !(0.0..=1.0).contains(&m.metallic)
        || !(0.0..=1.0).contains(&m.roughness)
        || m.emission < 0.
    {
        return Err(EngineError("Invalid instance or material".into()));
    }
    let range = meshes
        .get(model.mesh)
        .ok_or_else(|| EngineError("Unknown scene mesh".into()))?;
    let [x, y, z] = position;
    let [r, g, b] = m.albedo;
    let radius = scale * range[2];
    let data = [
        [x, y, z, radius],
        [r, g, b, m.metallic],
        [range[0], range[1], m.roughness, m.emission],
        axes[0],
        axes[1],
        axes[2],
    ];
    if !data.iter().flatten().all(|v| v.is_finite()) {
        return Err(EngineError("Non-finite model parameters".into()));
    }
    let visible = if let Some(culler) = culler {
        let sphere = BoundingSphere::new(Vector3::from_array(position), radius)
            .ok_or_else(|| EngineError("Invalid model bounds".into()))?;
        culler.frustum().intersects_sphere(sphere)
    } else {
        true
    };
    Ok(Packed {
        mesh: model.mesh,
        data,
        visible,
    })
}

pub(super) fn prepare(
    words: &mut Vec<[u8; 4]>,
    meshes: &Arc<[[f32; 4]]>,
    instances: &[Instance],
    models: &[(ModelComponent, Matrix4)],
    jobs: Option<&super::SceneThreading>,
    culler: Option<FrustumCuller>,
    mut lod: Option<super::lod::LodFrame<'_>>,
) -> EngineResult<ScenePreparationStats> {
    let n = instances.len() + models.len();
    let mut stats = ScenePreparationStats {
        models: n,
        ..Default::default()
    };
    let start = words.len();
    if culler.is_some() {
        words.resize(start + n * 24, [0; 4]);
    }
    let mut append = |i: usize, mut packed: Packed| {
        if let Some(frame) = &mut lod {
            frame.apply(i, packed.mesh, &mut packed.data, meshes);
        }
        let data = packed.data.as_flattened();
        if culler.is_some() {
            for (dst, value) in words[start + i * 24..][..24].iter_mut().zip(data) {
                *dst = value.to_ne_bytes();
            }
            if packed.visible {
                words.extend([(i as u32).to_ne_bytes(), [0; 4], [0; 4], [0; 4]]);
            } else {
                stats.cpu_culled += 1;
            }
        } else {
            words.extend(data.iter().map(|v| v.to_ne_bytes()));
        }
    };
    if let Some(jobs) = jobs {
        let inputs = instances
            .iter()
            .copied()
            .map(Input::Instance)
            .chain(models.iter().map(|&(m, w)| Input::Model(m, w)));
        let ranges = Arc::clone(meshes);
        jobs.packing.run(
            &jobs.jobs,
            n,
            inputs,
            move |input| pack(input, &ranges, culler.as_ref()),
            append,
        )?;
        stats.parallel_models = n;
    } else {
        if culler.is_none() {
            let mut index = 0;
            for group in instances.chunk_by(same_template) {
                let mut packed = pack(Input::Instance(group[0]), meshes, None)?;
                for instance in group {
                    if !instance.position.iter().all(|v| v.is_finite()) {
                        return Err(EngineError("Non-finite model parameters".into()));
                    }
                    packed.data[0][..3].copy_from_slice(&instance.position);
                    append(index, packed);
                    index += 1;
                }
            }
        } else {
            for (i, &instance) in instances.iter().enumerate() {
                append(i, pack(Input::Instance(instance), meshes, culler.as_ref())?);
            }
        }
        for (i, &(model, world)) in models.iter().enumerate() {
            append(
                instances.len() + i,
                pack(Input::Model(model, world), meshes, culler.as_ref())?,
            );
        }
    }
    Ok(stats)
}
