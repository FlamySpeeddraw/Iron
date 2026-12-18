use crate::Vector3;

use super::ModelVertex;

#[derive(Debug, Clone, PartialEq)]
pub struct ModelMeshData {
    pub name: String,
    pub vertices: Vec<ModelVertex>,
    pub indices: Vec<u32>,
    pub material_index: Option<usize>,
}

impl ModelMeshData {
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn index_count(&self) -> usize {
        self.indices.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn vertex_data(&self) -> Vec<f32> {
        let mut data = Vec::with_capacity(self.vertices.len() * ModelVertex::FLOAT_COUNT);

        for vertex in &self.vertices {
            data.extend_from_slice(&vertex.to_array());
        }

        data
    }

    pub fn is_valid(&self) -> bool {
        !self.vertices.is_empty()
            && !self.indices.is_empty()
            && self.indices.len().is_multiple_of(3)
            && self.vertices.iter().all(ModelVertex::is_finite)
            && self
                .indices
                .iter()
                .all(|&index| (index as usize) < self.vertices.len())
    }

    pub fn generate_normals(&mut self) -> bool {
        if !self.is_valid() {
            return false;
        }

        let mut normals = vec![Vector3::ZERO; self.vertices.len()];

        for triangle in self.indices.as_chunks::<3>().0 {
            let a = triangle[0] as usize;
            let b = triangle[1] as usize;
            let c = triangle[2] as usize;

            let p0 = self.vertices[a].position;
            let p1 = self.vertices[b].position;
            let p2 = self.vertices[c].position;

            let edge1 = p1 - p0;
            let edge2 = p2 - p0;

            let normal = edge1.cross(edge2);

            if !normal.is_finite() {
                return false;
            }

            normals[a] += normal;
            normals[b] += normal;
            normals[c] += normal;
        }

        if normals.iter().any(|normal| !normal.is_finite()) {
            return false;
        }

        for (vertex, normal) in self.vertices.iter_mut().zip(normals) {
            vertex.normal = normal.try_normalized().unwrap_or(Vector3::UP);
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vector2;

    fn triangle() -> ModelMeshData {
        ModelMeshData {
            name: String::from("Triangle"),
            vertices: vec![
                ModelVertex::new(Vector3::ZERO, Vector3::ZERO, Vector2::ZERO),
                ModelVertex::new(Vector3::X, Vector3::ZERO, Vector2::ZERO),
                ModelVertex::new(Vector3::Y, Vector3::ZERO, Vector2::ZERO),
            ],
            indices: vec![0, 1, 2],
            material_index: None,
        }
    }

    #[test]
    fn valid_triangle() {
        assert!(triangle().is_valid());
    }

    #[test]
    fn invalid_index() {
        let mut mesh = triangle();

        mesh.indices[2] = 10;

        assert!(!mesh.is_valid());
    }

    #[test]
    fn generate_triangle_normals() {
        let mut mesh = triangle();

        assert!(mesh.generate_normals());

        for vertex in mesh.vertices {
            assert_eq!(vertex.normal, Vector3::Z);
        }
    }

    #[test]
    fn packed_vertex_data() {
        assert_eq!(triangle().vertex_data().len(), 24);
    }

    #[test]
    fn triangle_count() {
        assert_eq!(triangle().triangle_count(), 1);
    }
}
