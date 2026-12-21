use std::path::Path;

use crate::{
    EngineError, EngineResult, ModelId, SamplerConfig, SamplerId, ShaderId, TextureConfig,
    TextureFormat, TextureId,
    assets::{AssetStatistics, ShaderAssetKey, TextureAssetKey},
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn load_shader_asset(
        &mut self,
        vertex: &Path,
        fragment: &Path,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ShaderId> {
        let key = ShaderAssetKey::new(vertex, fragment, variant)?;

        if let Some(id) = self.assets.shaders.acquire(&key)? {
            return Ok(id);
        }

        let id = self.create_shader_from_files(&key.vertex, &key.fragment, &key.variant)?;

        self.assets.shaders.insert(key, id);

        Ok(id)
    }

    pub(crate) fn load_texture_asset(
        &mut self,
        path: &Path,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        let key = TextureAssetKey::new(path, format, config)?;

        if let Some(id) = self.assets.textures.acquire(&key)? {
            return Ok(id);
        }

        let id = self.create_texture_2d_from_file(&key.path, format, config)?;

        self.assets.textures.insert(key, id);

        Ok(id)
    }

    pub(crate) fn load_sampler_asset(&mut self, config: SamplerConfig) -> EngineResult<SamplerId> {
        if let Some(id) = self.assets.samplers.acquire(&config)? {
            return Ok(id);
        }

        let id = self.create_sampler(config)?;

        self.assets.samplers.insert(config, id);

        Ok(id)
    }

    pub(crate) fn release_shader_asset(&mut self, id: ShaderId) -> EngineResult<()> {
        if !self.assets.shaders.release(id)? {
            return Ok(());
        }

        let result = self.destroy_shader(id);

        if self.shaders.get(id).is_none() {
            self.assets.shaders.remove(id);
        }

        result
    }

    pub(crate) fn release_texture_asset(&mut self, id: TextureId) -> EngineResult<()> {
        if !self.assets.textures.release(id)? {
            return Ok(());
        }

        let result = self.destroy_texture(id);

        if self.textures.get(id).is_none() {
            self.assets.textures.remove(id);
        }

        result
    }

    pub(crate) fn release_sampler_asset(&mut self, id: SamplerId) -> EngineResult<()> {
        if !self.assets.samplers.release(id)? {
            return Ok(());
        }

        let result = self.destroy_sampler(id);

        if self.samplers.get(id).is_none() {
            self.assets.samplers.remove(id);
        }

        result
    }

    pub(crate) fn release_model_asset(&mut self, id: ModelId) -> EngineResult<()> {
        if !self.assets.models.release(id)? {
            return Ok(());
        }

        let result = self.destroy_model(id);

        if self.models.get(id).is_none() {
            self.assets.models.remove(id);
        }

        result
    }

    pub(crate) fn shader_asset_references(&self, id: ShaderId) -> EngineResult<usize> {
        self.assets
            .shaders
            .references(id)
            .ok_or(EngineError::AssetNotFound)
    }

    pub(crate) fn texture_asset_references(&self, id: TextureId) -> EngineResult<usize> {
        self.assets
            .textures
            .references(id)
            .ok_or(EngineError::AssetNotFound)
    }

    pub(crate) fn sampler_asset_references(&self, id: SamplerId) -> EngineResult<usize> {
        self.assets
            .samplers
            .references(id)
            .ok_or(EngineError::AssetNotFound)
    }

    pub(crate) fn model_asset_references(&self, id: ModelId) -> EngineResult<usize> {
        self.assets
            .models
            .references(id)
            .ok_or(EngineError::AssetNotFound)
    }

    pub(crate) fn asset_statistics(&self) -> AssetStatistics {
        self.assets.statistics()
    }

    pub(crate) fn acquire_model_asset(
        &mut self,
        key: &crate::assets::ModelAssetKey,
    ) -> EngineResult<Option<ModelId>> {
        self.assets.models.acquire(key)
    }

    pub(crate) fn insert_model_asset(&mut self, key: crate::assets::ModelAssetKey, id: ModelId) {
        self.assets.models.insert(key, id);
    }
}
