use super::{EngineResult, ImportedMaterial, ImportedSkin, data::check, err};
use crate::{Mesh, MorphDelta, MorphTarget, Skeleton, Vector3, Vertex, VertexWeights};
use gltf::{
    Semantic,
    accessor::{DataType::*, Dimensions::*},
};
use std::collections::BTreeMap;

pub struct ImportedPrimitive {
    pub name: Option<String>,
    pub node: usize,
    pub skin: Option<usize>,
    pub material: Option<usize>,
    pub mesh: Mesh,
    pub tex_coords: BTreeMap<u32, Vec<[f32; 2]>>,
    pub colors: Vec<[f32; 4]>,
    pub tangents: Vec<[f32; 4]>,
    pub morph_weights: Vec<f32>,
}

fn validate(p: &gltf::Primitive<'_>) -> EngineResult<usize> {
    if p.mode() != gltf::mesh::Mode::Triangles {
        return Err(err("Only triangle primitives are supported"));
    }
    let count = p
        .get(&Semantic::Positions)
        .ok_or_else(|| err("Missing positions"))?
        .count();
    if count > u32::MAX as usize {
        return Err(err("Too many vertices"));
    }
    if let Some(a) = p.indices() {
        check(&a, Scalar, &[U8, U16, U32])?;
        if a.normalized() || !a.count().is_multiple_of(3) {
            return Err(err("Invalid triangle indices"));
        }
    }
    for (semantic, a) in p.attributes() {
        if a.count() != count {
            return Err(err("Vertex attribute count mismatch"));
        }
        match semantic {
            Semantic::Positions | Semantic::Normals => check(&a, Vec3, &[F32])?,
            Semantic::Tangents => check(&a, Vec4, &[F32])?,
            Semantic::Joints(0) if !a.normalized() => check(&a, Vec4, &[U8, U16])?,
            Semantic::TexCoords(_) | Semantic::Weights(0) | Semantic::Colors(0) => {
                let d = match semantic {
                    Semantic::TexCoords(_) => Vec2,
                    Semantic::Colors(_) if a.dimensions() == Vec3 => Vec3,
                    _ => Vec4,
                };
                check(&a, d, &[U8, U16, F32])?;
                if a.data_type() != F32 && !a.normalized() {
                    return Err(err("Integer weights, colors and UVs must be normalized"));
                }
            }
            _ => return Err(err("Unsupported vertex attribute set")),
        }
    }
    for target in p.morph_targets() {
        if target.tangents().is_some() {
            return Err(err("Morph tangents are unsupported"));
        }
        for a in [target.positions(), target.normals()].into_iter().flatten() {
            check(&a, Vec3, &[F32])?;
            if a.count() != count {
                return Err(err("Morph vertex count mismatch"));
            }
        }
    }
    Ok(count)
}

pub(super) fn primitive(
    node: &gltf::Node<'_>,
    p: gltf::Primitive<'_>,
    buffers: &[Vec<u8>],
    skeleton: &Skeleton,
    skins: &[ImportedSkin],
    materials: &[ImportedMaterial],
) -> EngineResult<ImportedPrimitive> {
    let count = validate(&p)?;
    let reader = p.reader(|b| Some(&buffers[b.index()]));
    let indices: Vec<_> = if p.indices().is_some() {
        reader
            .read_indices()
            .ok_or_else(|| err("Missing triangle data"))?
            .into_u32()
            .collect()
    } else {
        (0..count as u32).collect()
    };
    if !indices.len().is_multiple_of(3) || indices.iter().any(|&i| i as usize >= count) {
        return Err(err("Invalid triangle index"));
    }
    let mut vertices: Vec<_> = reader
        .read_positions()
        .ok_or_else(|| err("Missing positions"))?
        .map(|position| Vertex {
            position,
            normal: [0.; 3],
        })
        .collect();
    if let Some(normals) = reader.read_normals() {
        for (v, n) in vertices.iter_mut().zip(normals) {
            v.normal = n;
        }
    } else {
        for tri in indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vector3::from_array(vertices[i as usize].position));
            let n = (b - a).cross(c - a);
            for &i in tri {
                let v = &mut vertices[i as usize];
                v.normal = (Vector3::from_array(v.normal) + n).to_array();
            }
        }
        for v in &mut vertices {
            v.normal = Vector3::from_array(v.normal).normalized().to_array();
        }
    }
    let mut mesh = Mesh::from_indexed_vertices(vertices, indices)?;
    let mut tex_coords = BTreeMap::new();
    for (semantic, _) in p.attributes() {
        if let Semantic::TexCoords(set) = semantic {
            let values: Vec<_> = reader
                .read_tex_coords(set)
                .ok_or_else(|| err("Invalid texture coordinates"))?
                .into_f32()
                .collect();
            if values.iter().flatten().any(|v| !v.is_finite()) {
                return Err(err("Non-finite UV"));
            }
            tex_coords.insert(set, values);
        }
    }
    let material = p.material().index();
    if let Some(id) = material {
        let m = &materials[id];
        for slot in [
            m.base_color_map,
            m.metallic_roughness_map,
            m.normal_map,
            m.occlusion_map,
            m.emissive_map,
        ]
        .into_iter()
        .flatten()
        {
            if !tex_coords.contains_key(&slot.tex_coord) {
                return Err(err("Material references a missing UV set"));
            }
        }
    }
    let colors = reader
        .read_colors(0)
        .map(|v| v.into_rgba_f32().collect::<Vec<_>>())
        .unwrap_or_default();
    let tangents = reader
        .read_tangents()
        .map(|t| t.collect::<Vec<_>>())
        .unwrap_or_default();
    if colors.iter().flatten().any(|v| !(0.0..=1.).contains(v))
        || tangents
            .iter()
            .any(|t| t[3].abs() != 1. || t.iter().any(|v| !v.is_finite()))
    {
        return Err(err("Invalid vertex color or tangent"));
    }
    let skin = node.skin().map(|s| s.index());
    match (skin, reader.read_joints(0), reader.read_weights(0)) {
        (Some(id), Some(j), Some(w)) => {
            let weights = j
                .into_u16()
                .zip(w.into_f32())
                .map(|(joints, weights)| VertexWeights {
                    joints: joints.map(u32::from),
                    weights,
                })
                .collect();
            mesh = mesh.with_palette(skeleton, weights, Some(skins[id].joints.clone()))?;
        }
        (None, None, None) => {}
        _ => return Err(err("Skin requires matching joint and weight sets")),
    }
    let mut targets = Vec::new();
    for (i, (mut positions, mut normals, _)) in reader.read_morph_targets().enumerate() {
        let deltas = (0..count)
            .map(|_| MorphDelta {
                position: positions
                    .as_mut()
                    .and_then(Iterator::next)
                    .unwrap_or_default(),
                normal: normals
                    .as_mut()
                    .and_then(Iterator::next)
                    .unwrap_or_default(),
            })
            .collect();
        targets.push(MorphTarget {
            name: format!("Target {i}"),
            deltas,
        });
    }
    let source = node.mesh().ok_or_else(|| err("Missing mesh"))?;
    let morph_weights = node
        .weights()
        .or_else(|| source.weights())
        .map_or_else(|| vec![0.; targets.len()], |w| w.to_vec());
    if morph_weights.len() != targets.len()
        || morph_weights.iter().any(|w| !(-1.0..=1.).contains(w))
    {
        return Err(err("Invalid default morph weights"));
    }
    if !targets.is_empty() {
        mesh = mesh.with_morph_targets(targets)?;
    }
    Ok(ImportedPrimitive {
        name: source.name().map(str::to_owned),
        node: node.index(),
        skin,
        material,
        mesh,
        tex_coords,
        colors,
        tangents,
        morph_weights,
    })
}
