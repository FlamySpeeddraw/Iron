use crate::{
    EngineResult,
    graphics::{
        materials::{MaterialId, MaterialTexture},
        samplers::SamplerId,
        textures::TextureId,
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn set_material_texture(
        &mut self,
        id: MaterialId,
        name: &str,
        texture: TextureId,
        sampler: Option<SamplerId>,
        unit: u32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer
            .set_material_texture(id, name, texture, sampler, unit)
    }

    pub fn material_texture(
        &self,
        id: MaterialId,
        name: &str,
    ) -> EngineResult<Option<MaterialTexture>> {
        self.renderer.material_texture(id, name)
    }

    pub fn remove_material_texture(
        &mut self,
        id: MaterialId,
        name: &str,
    ) -> EngineResult<Option<MaterialTexture>> {
        self.renderer.remove_material_texture(id, name)
    }

    pub fn material_texture_count(&self, id: MaterialId) -> EngineResult<usize> {
        self.renderer.material_texture_count(id)
    }
}
