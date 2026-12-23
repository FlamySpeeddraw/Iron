use crate::{EngineError, EngineResult};
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct VertexWeights {
    pub joints: [u32; 4],
    pub weights: [f32; 4],
}

pub struct Mesh {
    indices: Vec<u32>,
    pub(super) morphs: Vec<super::MorphTarget>,
    pub(super) skin: Option<(crate::Skeleton, Vec<VertexWeights>)>,
    pub(super) occluder: bool,
    pub(super) vertices: Vec<Vertex>,
    pub(super) radius: f32,
}
impl Mesh {
    pub fn from_indexed_geometry(geometry: &crate::Geometry) -> EngineResult<Self> {
        let vertices = geometry
            .vertices()
            .iter()
            .map(|v| Vertex {
                position: v.position.to_array(),
                normal: v.normal.to_array(),
            })
            .collect();
        Self::build(vertices, geometry.indices().to_vec())
    }
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }
    pub fn draw_count(&self) -> usize {
        if self.indices.is_empty() {
            self.vertices.len()
        } else {
            self.indices.len()
        }
    }
    pub(super) fn vertex_index(&self, corner: usize) -> u32 {
        if self.indices.is_empty() {
            corner as u32
        } else {
            self.indices[corner]
        }
    }
    pub fn from_geometry(geometry: &crate::Geometry) -> EngineResult<Self> {
        let vertices = geometry
            .indices()
            .iter()
            .map(|&index| {
                let v = &geometry.vertices()[index as usize];
                Vertex {
                    position: v.position.to_array(),
                    normal: v.normal.to_array(),
                }
            })
            .collect();
        Self::new(vertices)
    }
    pub fn new(vertices: Vec<Vertex>) -> EngineResult<Self> {
        Self::build(vertices, Vec::new())
    }
    fn build(vertices: Vec<Vertex>, indices: Vec<u32>) -> EngineResult<Self> {
        if vertices.is_empty()
            || (indices.is_empty() && !vertices.len().is_multiple_of(3))
            || vertices.len() > u32::MAX as usize
        {
            return Err(EngineError("Expected a nonempty triangle list".into()));
        }
        let mut radius = 0.0f32;
        for v in &vertices {
            let norm = |a: [f32; 3]| a.iter().map(|x| x * x).sum::<f32>().sqrt();
            if v.position.iter().chain(&v.normal).any(|x| !x.is_finite())
                || norm(v.normal) < 1e-6
                || !norm(v.normal).is_finite()
                || !norm(v.position).is_finite()
            {
                return Err(EngineError("Invalid vertex".into()));
            }
            radius = radius.max(norm(v.position));
        }
        Ok(Self {
            vertices,
            indices,
            radius,
            occluder: false,
            skin: None,
            morphs: Vec::new(),
        })
    }
    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }
    pub fn with_skin(
        mut self,
        skeleton: &crate::Skeleton,
        mut influences: Vec<VertexWeights>,
    ) -> EngineResult<Self> {
        if influences.len() != self.vertices.len() {
            return Err(EngineError("Expected one weight set per vertex".into()));
        }
        for v in &mut influences {
            let sum = v.weights.iter().sum::<f32>();
            if !sum.is_normal()
                || sum <= 0.
                || v.weights.iter().any(|&w| w < 0.)
                || v.joints
                    .iter()
                    .any(|&j| j as usize >= skeleton.bones().len())
            {
                return Err(EngineError("Invalid skin weights or joint indices".into()));
            }
            v.weights = v.weights.map(|w| w / sum);
        }
        self.skin = Some((skeleton.clone(), influences));
        Ok(self)
    }
    pub fn with_occluder(mut self, enabled: bool) -> Self {
        self.occluder = enabled;
        self
    }
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
    pub fn load_obj(path: impl AsRef<std::path::Path>) -> EngineResult<Self> {
        let (models, _) = tobj::load_obj(
            path.as_ref(),
            &tobj::LoadOptions {
                triangulate: true,
                single_index: true,
                ignore_lines: true,
                ignore_points: true,
            },
        )
        .map_err(|e| EngineError(e.to_string()))?;
        let mut vertices = Vec::new();
        for model in models {
            let mesh = model.mesh;
            for face in mesh.indices.as_chunks::<3>().0 {
                let mut tri = [Vertex {
                    position: [0.; 3],
                    normal: [0.; 3],
                }; 3];
                for (v, &index) in tri.iter_mut().zip(face) {
                    let i = index as usize * 3;
                    v.position.copy_from_slice(
                        mesh.positions
                            .get(i..i + 3)
                            .ok_or_else(|| EngineError("Invalid OBJ position".into()))?,
                    );
                    if let Some(n) = mesh.normals.get(i..i + 3) {
                        v.normal.copy_from_slice(n);
                    }
                }
                if mesh.normals.is_empty() {
                    let [a, b, c] = tri.map(|v| v.position);
                    let [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                    let [u, v, w] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                    for vertex in &mut tri {
                        vertex.normal = [y * w - z * v, z * u - x * w, x * v - y * u];
                    }
                }
                vertices.extend(tri);
            }
        }
        Self::new(vertices)
    }
}
