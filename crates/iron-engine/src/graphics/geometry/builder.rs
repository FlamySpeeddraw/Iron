use super::{Geometry, SurfaceVertex};
use crate::{EngineError, EngineResult, Vector2, Vector3, Vector4};

#[derive(Default)]
pub struct MeshBuilder {
    vertices: Vec<SurfaceVertex>,
    indices: Vec<u32>,
}
impl MeshBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    pub(super) fn with_capacity(vertices: usize, indices: usize) -> EngineResult<Self> {
        let mut builder = Self::new();
        builder
            .vertices
            .try_reserve_exact(vertices)
            .map_err(|e| EngineError(e.to_string()))?;
        builder
            .indices
            .try_reserve_exact(indices)
            .map_err(|e| EngineError(e.to_string()))?;
        Ok(builder)
    }
    pub fn add_vertex(&mut self, position: Vector3, uv: Vector2) -> EngineResult<u32> {
        if !position.length_squared().is_finite()
            || !uv.is_finite()
            || self.vertices.len() >= u32::MAX as usize
        {
            return Err(EngineError("Invalid surface vertex or vertex count".into()));
        }
        let id = self.vertices.len() as u32;
        self.vertices.push(SurfaceVertex {
            position,
            uv,
            normal: Vector3::ZERO,
            tangent: Vector4::ZERO,
        });
        Ok(id)
    }
    pub fn add_triangle(&mut self, indices: [u32; 3]) -> EngineResult<()> {
        if self.indices.len() > u32::MAX as usize - 3
            || indices.iter().any(|&i| i as usize >= self.vertices.len())
        {
            return Err(EngineError("Invalid triangle index or index count".into()));
        }
        let [a, b, c] = indices.map(|i| self.vertices[i as usize]);
        let area = (b.position - a.position).cross(c.position - a.position);
        let u = b.uv - a.uv;
        let v = c.uv - a.uv;
        let det = u.x * v.y - u.y * v.x;
        if !area.is_finite() || area == Vector3::ZERO || !det.is_normal() {
            return Err(EngineError("Degenerate triangle or UV mapping".into()));
        }
        self.indices.extend(indices);
        Ok(())
    }
    pub(super) fn add_framed(
        &mut self,
        position: Vector3,
        uv: Vector2,
        normal: Vector3,
        tangent: Vector3,
    ) -> EngineResult<u32> {
        let id = self.add_vertex(position, uv)?;
        let v = &mut self.vertices[id as usize];
        v.normal = normal;
        v.tangent = Vector4::from_vector3(tangent, 1.);
        Ok(id)
    }
    pub(super) fn finish(self) -> Geometry {
        Geometry {
            vertices: self.vertices,
            indices: self.indices,
        }
    }
    pub fn build(mut self) -> EngineResult<Geometry> {
        if self.indices.is_empty() {
            return Err(EngineError("Expected surface triangles".into()));
        }
        let mut bitangents = vec![Vector3::ZERO; self.vertices.len()];
        for tri in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| self.vertices[i as usize]);
            let p = b.position - a.position;
            let q = c.position - a.position;
            let normal = p.cross(q);
            let u = b.uv - a.uv;
            let v = c.uv - a.uv;
            let det = u.x * v.y - u.y * v.x;
            let tangent = (p * v.y - q * u.y) / det;
            let bitangent = (q * u.x - p * v.x) / det;
            for &i in tri {
                let i = i as usize;
                let vertex = &mut self.vertices[i];
                vertex.normal += normal;
                vertex.tangent += Vector4::from_direction(tangent);
                bitangents[i] += bitangent;
            }
        }
        for (vertex, b) in self.vertices.iter_mut().zip(bitangents) {
            let n = vertex
                .normal
                .try_normalized()
                .ok_or_else(|| EngineError("Unused vertex or cancelling normals".into()))?;
            let t = Vector3::new(vertex.tangent.x, vertex.tangent.y, vertex.tangent.z);
            let t = (t - n * n.dot(t))
                .try_normalized()
                .ok_or_else(|| EngineError("Undefined surface tangent".into()))?;
            let direction = n.cross(t).dot(b);
            if !direction.is_finite() || direction == 0. {
                return Err(EngineError("Undefined tangent handedness".into()));
            }
            vertex.normal = n;
            vertex.tangent = Vector4::from_vector3(t, direction.signum());
        }
        Ok(self.finish())
    }
}
