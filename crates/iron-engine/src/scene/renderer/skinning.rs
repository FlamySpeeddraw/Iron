use super::{EngineError, EngineResult, Mesh, SceneRenderer, push};
use crate::{Matrix4, Skeleton, SkeletonPose};

struct Binding {
    mesh: usize,
    skeleton: Skeleton,
    radius: f32,
    first: usize,
    palette: Option<super::super::mesh::JointPalette>,
}
#[derive(Default)]
pub(super) struct Skinning {
    bindings: Vec<Binding>,
    matrices: Vec<Matrix4>,
    scratch: Vec<Matrix4>,
    start: usize,
}

impl Skinning {
    pub fn new(meshes: &[&Mesh], start: usize) -> EngineResult<Self> {
        let mut state = Self {
            start,
            ..Default::default()
        };
        for (mesh, m) in meshes.iter().enumerate() {
            if let Some(skin) = &m.skin {
                if m.occluder {
                    return Err(EngineError(
                        "Skinned meshes cannot be static occluders".into(),
                    ));
                }
                state.bindings.push(Binding {
                    mesh,
                    skeleton: skin.skeleton.clone(),
                    palette: skin.palette.clone(),
                    radius: m.radius,
                    first: state.matrices.len(),
                });
                state
                    .matrices
                    .resize(state.matrices.len() + skin.len(), Matrix4::IDENTITY);
            }
        }
        Ok(state)
    }
    pub fn rows(&self) -> usize {
        self.matrices.len() * 4
    }
    pub fn contains(&self, mesh: usize) -> bool {
        self.bindings.iter().any(|b| b.mesh == mesh)
    }
    pub fn append(&self, words: &mut Vec<[u8; 4]>) {
        if self.matrices.is_empty() {
            return;
        }
        words.resize(super::HEADER + self.start * 4, [0; 4]);
        for m in &self.matrices {
            words.extend(m.to_array().map(f32::to_ne_bytes));
        }
    }
    pub fn influences(&self, meshes: &[&Mesh], words: &mut Vec<[u8; 4]>) {
        for b in &self.bindings {
            let base = (self.start + b.first * 4) as u32;
            for v in &meshes[b.mesh].skin.as_ref().unwrap().weights {
                words.extend(v.joints.map(|j| (base + j * 4).to_ne_bytes()));
                push(words, v.weights);
            }
        }
    }
    fn update(&mut self, mesh: usize, pose: &SkeletonPose) -> EngineResult<f32> {
        self.write(mesh, pose.skeleton(), pose.global_matrices())
    }
    pub fn initialize(&mut self, mesh: usize, skeleton: &Skeleton) -> EngineResult<f32> {
        self.write(mesh, skeleton, skeleton.bind_matrices())
    }
    fn write(
        &mut self,
        mesh: usize,
        skeleton: &Skeleton,
        globals: &[Matrix4],
    ) -> EngineResult<f32> {
        let b = self
            .bindings
            .iter()
            .find(|b| b.mesh == mesh)
            .ok_or_else(|| EngineError("Expected a skinned mesh".into()))?;
        if !b.skeleton.same_rig(skeleton) {
            return Err(EngineError("Incompatible mesh skeleton".into()));
        }
        self.scratch.clear();
        let mut radius = b.radius;
        let count = b.palette.as_ref().map_or(globals.len(), |p| p.len());
        for i in 0..count {
            let (node, inverse) = b
                .palette
                .as_ref()
                .map_or_else(|| (i, b.skeleton.inverse_bind_matrices()[i]), |p| p[i]);
            let m = globals[node] * inverse;
            let stretch =
                (m.x_axis.length_squared() + m.y_axis.length_squared() + m.z_axis.length_squared())
                    .sqrt();
            let bound = m.transform_point_3d(crate::Vector3::ZERO).length() + stretch * b.radius;
            if !m.is_finite() || !bound.is_finite() {
                return Err(EngineError("Skin matrix or bounds overflow".into()));
            }
            radius = radius.max(bound);
            self.scratch.push(m);
        }
        self.matrices[b.first..b.first + self.scratch.len()].copy_from_slice(&self.scratch);
        Ok(radius)
    }
}
impl SceneRenderer {
    pub fn set_skin_pose(&mut self, mesh: usize, pose: &SkeletonPose) -> EngineResult<()> {
        let radius = self.skinning.update(mesh, pose)?;
        std::sync::Arc::make_mut(&mut self.meshes)[mesh][2] = radius;
        self.spatial_ready = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bone, Transform, Vector3, Vertex, VertexWeights};

    fn rig() -> Skeleton {
        Skeleton::new(vec![Bone {
            name: "joint".into(),
            parent: None,
            bind_local: Transform::from_position(Vector3::ONE),
        }])
        .unwrap()
    }
    fn mesh() -> Mesh {
        Mesh::new(vec![
            Vertex {
                position: [1., 0., 0.],
                normal: [0., 0., 1.]
            };
            3
        ])
        .unwrap()
    }
    fn weights() -> VertexWeights {
        VertexWeights {
            joints: [0; 4],
            weights: [1., 3., 0., 0.],
        }
    }
    #[test]
    fn rejects_invalid_influences() {
        let s = rig();
        assert!(mesh().with_skin(&s, vec![weights(); 2]).is_err());
        for w in [[0.; 4], [-1., 2., 0., 0.], [f32::NAN; 4], [f32::MAX; 4]] {
            assert!(
                mesh()
                    .with_skin(
                        &s,
                        vec![
                            VertexWeights {
                                weights: w,
                                ..weights()
                            };
                            3
                        ]
                    )
                    .is_err()
            );
        }
        assert!(
            mesh()
                .with_skin(
                    &s,
                    vec![
                        VertexWeights {
                            joints: [1; 4],
                            ..weights()
                        };
                        3
                    ]
                )
                .is_err()
        );
    }
    #[test]
    fn palettes_have_distinct_addresses_and_cancel_bind_transforms() {
        let s = rig();
        let m = mesh().with_skin(&s, vec![weights(); 3]).unwrap();
        let meshes = [&m, &m];
        let mut state = Skinning::new(&meshes, 7).unwrap();
        let mut words = Vec::new();
        state.influences(&meshes, &mut words);
        assert_eq!(u32::from_ne_bytes(words[0]), 7);
        assert_eq!(u32::from_ne_bytes(words[24]), 11);
        assert_eq!(f32::from_ne_bytes(words[5]), 0.75);
        assert!(state.update(0, &SkeletonPose::new(&rig())).is_err());
        state.update(1, &SkeletonPose::new(&s)).unwrap();
        assert_eq!(state.matrices[1], Matrix4::IDENTITY);
        assert!(Skinning::new(&[&m.with_occluder(true)], 7).is_err());
    }
}
