use crate::{Vector2, Vector3, Vector4};

#[derive(Debug, Clone, Copy)]
pub struct SurfaceVertex {
    pub position: Vector3,
    pub normal: Vector3,
    pub tangent: Vector4,
    pub uv: Vector2,
}

#[derive(Debug)]
pub struct Geometry {
    pub(super) vertices: Vec<SurfaceVertex>,
    pub(super) indices: Vec<u32>,
}
impl Geometry {
    pub fn vertices(&self) -> &[SurfaceVertex] {
        &self.vertices
    }
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}
