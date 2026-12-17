use crate::graphics::{samplers::SamplerId, textures::TextureId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialTexture {
    pub texture: TextureId,
    pub sampler: Option<SamplerId>,
    pub unit: u32,
}

impl MaterialTexture {
    pub const fn new(texture: TextureId, sampler: Option<SamplerId>, unit: u32) -> Self {
        Self {
            texture,
            sampler,
            unit,
        }
    }

    pub const fn without_sampler(texture: TextureId, unit: u32) -> Self {
        Self::new(texture, None, unit)
    }

    pub const fn with_sampler(texture: TextureId, sampler: SamplerId, unit: u32) -> Self {
        Self::new(texture, Some(sampler), unit)
    }
}
