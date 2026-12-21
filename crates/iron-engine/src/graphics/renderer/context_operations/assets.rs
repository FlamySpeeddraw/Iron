use std::path::Path;

use crate::{
    AssetStatistics, EngineResult, ModelId, SamplerConfig, SamplerId, ShaderId, TextureConfig,
    TextureFormat, TextureId, assets::ModelAssetKey,
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn load_shader_asset(
        &mut self,
        vertex: impl AsRef<Path>,
        fragment: impl AsRef<Path>,
    ) -> EngineResult<ShaderId> {
        self.load_shader_variant_asset(vertex, fragment, &crate::ShaderVariant::default())
    }

    pub fn load_shader_variant_asset(
        &mut self,
        vertex: impl AsRef<Path>,
        fragment: impl AsRef<Path>,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ShaderId> {
        self.ensure_current();
        self.renderer
            .load_shader_asset(vertex.as_ref(), fragment.as_ref(), variant)
    }

    pub fn load_texture_asset(
        &mut self,
        path: impl AsRef<Path>,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        self.ensure_current();

        self.renderer
            .load_texture_asset(path.as_ref(), format, config)
    }

    pub fn load_sampler_asset(&mut self, config: SamplerConfig) -> EngineResult<SamplerId> {
        self.ensure_current();

        self.renderer.load_sampler_asset(config)
    }

    pub fn load_model_asset(
        &mut self,
        path: impl AsRef<Path>,
        shader: ShaderId,
    ) -> EngineResult<ModelId> {
        self.ensure_current();

        let key = ModelAssetKey::new(path.as_ref(), shader)?;

        if let Some(id) = self.renderer.acquire_model_asset(&key)? {
            return Ok(id);
        }

        let id = self.load_model(&key.path, shader)?;

        self.renderer.insert_model_asset(key, id);

        Ok(id)
    }

    pub fn release_shader_asset(&mut self, id: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.release_shader_asset(id)
    }

    pub fn release_texture_asset(&mut self, id: TextureId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.release_texture_asset(id)
    }

    pub fn release_sampler_asset(&mut self, id: SamplerId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.release_sampler_asset(id)
    }

    pub fn release_model_asset(&mut self, id: ModelId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.release_model_asset(id)
    }

    pub fn shader_asset_references(&self, id: ShaderId) -> EngineResult<usize> {
        self.renderer.shader_asset_references(id)
    }

    pub fn texture_asset_references(&self, id: TextureId) -> EngineResult<usize> {
        self.renderer.texture_asset_references(id)
    }

    pub fn sampler_asset_references(&self, id: SamplerId) -> EngineResult<usize> {
        self.renderer.sampler_asset_references(id)
    }

    pub fn model_asset_references(&self, id: ModelId) -> EngineResult<usize> {
        self.renderer.model_asset_references(id)
    }

    pub fn asset_statistics(&self) -> AssetStatistics {
        self.renderer.asset_statistics()
    }
}
