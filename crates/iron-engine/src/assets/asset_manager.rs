use crate::{ModelId, SamplerConfig, SamplerId, ShaderId, TextureId};

use super::{AssetCache, AssetStatistics, ModelAssetKey, ShaderAssetKey, TextureAssetKey};

#[derive(Default)]
pub(crate) struct AssetManager {
    pub(crate) shaders: AssetCache<ShaderAssetKey, ShaderId>,

    pub(crate) textures: AssetCache<TextureAssetKey, TextureId>,

    pub(crate) samplers: AssetCache<SamplerConfig, SamplerId>,

    pub(crate) models: AssetCache<ModelAssetKey, ModelId>,
}

impl AssetManager {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn statistics(&self) -> AssetStatistics {
        AssetStatistics {
            shaders: self.shaders.len(),
            textures: self.textures.len(),
            samplers: self.samplers.len(),
            models: self.models.len(),

            shader_references: self.shaders.total_references(),

            texture_references: self.textures.total_references(),

            sampler_references: self.samplers.total_references(),

            model_references: self.models.total_references(),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.models.clear();
        self.samplers.clear();
        self.textures.clear();
        self.shaders.clear();
    }
}
