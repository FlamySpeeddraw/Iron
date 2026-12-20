use std::path::{Path, PathBuf};

use iron_math::{Aabb, BoundingSphere};

use crate::EngineResult;

use super::{ModelMaterialData, ModelMeshData, ObjLoader};

#[derive(Debug, Clone, PartialEq)]
pub struct ModelData {
    pub source: PathBuf,
    pub meshes: Vec<ModelMeshData>,
    pub materials: Vec<ModelMaterialData>,
}

impl ModelData {
    pub fn load_obj(path: impl AsRef<Path>) -> EngineResult<Self> {
        ObjLoader::load(path)
    }

    pub fn mesh_count(&self) -> usize {
        self.meshes.len()
    }

    pub fn material_count(&self) -> usize {
        self.materials.len()
    }

    pub fn vertex_count(&self) -> usize {
        self.meshes.iter().map(ModelMeshData::vertex_count).sum()
    }

    pub fn index_count(&self) -> usize {
        self.meshes.iter().map(ModelMeshData::index_count).sum()
    }

    pub fn triangle_count(&self) -> usize {
        self.meshes.iter().map(ModelMeshData::triangle_count).sum()
    }

    pub fn bounds(&self) -> Option<Aabb> {
        Aabb::from_points(
            self.meshes
                .iter()
                .flat_map(|mesh| mesh.vertices.iter())
                .map(|vertex| vertex.position),
        )
    }

    pub fn bounding_sphere(&self) -> Option<BoundingSphere> {
        BoundingSphere::from_aabb(self.bounds()?)
    }

    pub fn is_valid(&self) -> bool {
        !self.meshes.is_empty()
            && self.materials.iter().all(ModelMaterialData::is_valid)
            && self.meshes.iter().all(|mesh| {
                mesh.is_valid()
                    && mesh
                        .material_index
                        .is_none_or(|index| index < self.materials.len())
            })
    }
}
