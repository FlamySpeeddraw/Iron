mod hierarchy;
#[cfg(test)]
mod tests;

use super::Mesh;
use crate::{Matrix4, Vector3};
use hierarchy::Hierarchy;
use std::collections::HashMap;

pub(super) struct Occlusion {
    triangles: HashMap<u32, Vec<[Vector3; 3]>>,
    depth: Hierarchy,
    pub enabled: bool,
}

fn point(words: &[[u8; 4]], index: usize) -> Vector3 {
    Vector3::new(
        f32::from_ne_bytes(words[index]),
        f32::from_ne_bytes(words[index + 1]),
        f32::from_ne_bytes(words[index + 2]),
    )
}

impl Occlusion {
    pub fn new(meshes: &[&Mesh], ranges: &[[f32; 4]]) -> Option<Self> {
        let mut triangles = HashMap::new();
        for (mesh, range) in meshes.iter().zip(ranges) {
            if mesh.occluder {
                triangles.insert(
                    range[0].to_bits(),
                    (0..mesh.draw_count())
                        .step_by(3)
                        .map(|first| {
                            std::array::from_fn(|j| {
                                Vector3::from_array(
                                    mesh.vertices[mesh.vertex_index(first + j) as usize].position,
                                )
                            })
                        })
                        .collect(),
                );
            }
        }
        (!triangles.is_empty()).then(|| Self {
            triangles,
            depth: Hierarchy::new(),
            enabled: true,
        })
    }

    pub fn filter(
        &mut self,
        matrix: Matrix4,
        extent: [u32; 2],
        words: &mut Vec<[u8; 4]>,
        count: usize,
        gpu: bool,
        mut spatial: Option<&mut super::SpatialIndex>,
    ) -> usize {
        if count == 0 {
            return 0;
        }
        let start = super::renderer::HEADER;
        let end = start + 24 * count;
        let (data, indices) = words[start..].split_at_mut(24 * count);
        let candidates = if gpu { count } else { indices.len() / 4 };
        let index = |i: usize, indices: &[[u8; 4]]| {
            if gpu {
                i
            } else {
                u32::from_ne_bytes(indices[i * 4]) as usize
            }
        };
        self.depth.reset(matrix, extent);
        for i in 0..candidates {
            let base = index(i, indices) * 24;
            let Some(triangles) = self.triangles.get(&u32::from_ne_bytes(data[base + 8])) else {
                continue;
            };
            let origin = point(data, base);
            let [x, y, z] = [12, 16, 20].map(|offset| point(data, base + offset));
            for tri in triangles {
                self.depth
                    .rasterize(tri.map(|v| origin + x * v.x + y * v.y + z * v.z));
            }
        }
        if !self.depth.covered {
            if gpu {
                for object in data.as_chunks_mut::<24>().0 {
                    object[15] = [0; 4];
                }
            }
            return 0;
        }
        self.depth.build();
        if let Some(index) = spatial.as_deref_mut() {
            index.occlude(|bounds| self.depth.hidden_bounds(bounds));
        }
        let mut hidden = 0;
        for i in 0..candidates {
            let k = index(i, indices);
            let base = 24 * k;
            let skip = !self
                .triangles
                .contains_key(&u32::from_ne_bytes(data[base + 8]))
                && (spatial.as_ref().is_some_and(|s| s.hidden(k))
                    || self
                        .depth
                        .hidden(point(data, base), f32::from_ne_bytes(data[base + 3])));
            if gpu {
                data[base + 15] = f32::from(skip).to_ne_bytes();
            } else if !skip {
                indices[4 * (i - hidden)] = (k as u32).to_ne_bytes();
            }
            hidden += usize::from(skip);
        }
        if !gpu {
            words.truncate(end + 4 * (candidates - hidden));
        }
        hidden
    }
}
