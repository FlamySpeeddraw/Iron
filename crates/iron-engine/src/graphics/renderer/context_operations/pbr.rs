use crate::{
    EngineResult,
    graphics::{
        materials::MaterialId,
        pbr::{PbrMaterialProperties, PbrMaterialTextures, PbrTextureSlot},
        samplers::SamplerId,
        shaders::ShaderId,
        textures::TextureId,
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_pbr_material(
        &mut self,
        shader: ShaderId,
        properties: PbrMaterialProperties,
        textures: PbrMaterialTextures,
    ) -> EngineResult<MaterialId> {
        self.ensure_current();

        self.renderer
            .create_pbr_material(shader, properties, textures)
    }

    pub fn set_pbr_material_properties(
        &mut self,
        id: MaterialId,
        properties: PbrMaterialProperties,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_pbr_material_properties(id, properties)
    }

    pub fn set_pbr_material_textures(
        &mut self,
        id: MaterialId,
        textures: PbrMaterialTextures,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_pbr_material_textures(id, textures)
    }

    pub fn set_pbr_material_texture(
        &mut self,
        id: MaterialId,
        slot: PbrTextureSlot,
        texture: Option<TextureId>,
        sampler: Option<SamplerId>,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer
            .set_pbr_material_texture(id, slot, texture, sampler)
    }

    pub fn set_pbr_material_normal_strength(
        &mut self,
        id: MaterialId,
        strength: f32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_pbr_material_normal_strength(id, strength)
    }

    pub fn set_pbr_material_tiling(
        &mut self,
        id: MaterialId,
        tiling: [f32; 2],
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_pbr_material_tiling(id, tiling)
    }
}
