#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AssetStatistics {
    pub shaders: usize,
    pub textures: usize,
    pub samplers: usize,
    pub models: usize,
    pub shader_references: usize,
    pub texture_references: usize,
    pub sampler_references: usize,
    pub model_references: usize,
}

impl AssetStatistics {
    pub fn total_assets(&self) -> usize {
        self.shaders
            .saturating_add(self.textures)
            .saturating_add(self.samplers)
            .saturating_add(self.models)
    }

    pub fn total_references(&self) -> usize {
        self.shader_references
            .saturating_add(self.texture_references)
            .saturating_add(self.sampler_references)
            .saturating_add(self.model_references)
    }

    pub fn shared_references(&self) -> usize {
        self.total_references().saturating_sub(self.total_assets())
    }

    pub fn is_empty(&self) -> bool {
        self.total_assets() == 0
    }
}
