use iron_math::Aabb;

use crate::graphics::{
    geometry::MeshId, materials::MaterialId, resources::ResourceId, samplers::SamplerId,
    shaders::ShaderId, textures::TextureId,
};

pub enum ModelResource {}

pub type ModelId = ResourceId<ModelResource>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ModelPart {
    pub mesh: MeshId,
    pub material: MaterialId,
}

pub(crate) struct Model {
    pub shader: ShaderId,
    pub parts: Vec<ModelPart>,
    pub meshes: Vec<MeshId>,
    pub materials: Vec<MaterialId>,
    pub textures: Vec<TextureId>,
    pub sampler: Option<SamplerId>,
    pub bounds: Aabb,
}

impl Model {
    pub(crate) fn new(shader: ShaderId, bounds: Aabb) -> Self {
        Self {
            shader,
            parts: Vec::new(),
            meshes: Vec::new(),
            materials: Vec::new(),
            textures: Vec::new(),
            sampler: None,
            bounds,
        }
    }

    pub(crate) fn mesh_count(&self) -> usize {
        self.parts.len()
    }

    pub(crate) fn material_count(&self) -> usize {
        self.materials.len()
    }

    pub(crate) fn texture_count(&self) -> usize {
        self.textures.len()
    }
}
