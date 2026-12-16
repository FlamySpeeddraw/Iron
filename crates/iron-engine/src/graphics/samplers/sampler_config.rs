use crate::graphics::textures::{TextureConfig, TextureMagFilter, TextureMinFilter, TextureWrap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SamplerConfig {
    pub min_filter: TextureMinFilter,
    pub mag_filter: TextureMagFilter,
    pub wrap_s: TextureWrap,
    pub wrap_t: TextureWrap,
    pub wrap_r: TextureWrap,
}

impl Default for SamplerConfig {
    fn default() -> Self {
        Self::linear_mipmap()
    }
}

impl SamplerConfig {
    pub const fn nearest() -> Self {
        Self {
            min_filter: TextureMinFilter::Nearest,
            mag_filter: TextureMagFilter::Nearest,
            wrap_s: TextureWrap::Repeat,
            wrap_t: TextureWrap::Repeat,
            wrap_r: TextureWrap::Repeat,
        }
    }

    pub const fn linear() -> Self {
        Self {
            min_filter: TextureMinFilter::Linear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::Repeat,
            wrap_t: TextureWrap::Repeat,
            wrap_r: TextureWrap::Repeat,
        }
    }

    pub const fn linear_mipmap() -> Self {
        Self {
            min_filter: TextureMinFilter::LinearMipmapLinear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::Repeat,
            wrap_t: TextureWrap::Repeat,
            wrap_r: TextureWrap::Repeat,
        }
    }

    pub const fn pixel_art() -> Self {
        Self {
            min_filter: TextureMinFilter::Nearest,
            mag_filter: TextureMagFilter::Nearest,
            wrap_s: TextureWrap::ClampToEdge,
            wrap_t: TextureWrap::ClampToEdge,
            wrap_r: TextureWrap::ClampToEdge,
        }
    }

    pub const fn clamp_to_edge() -> Self {
        Self {
            min_filter: TextureMinFilter::Linear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::ClampToEdge,
            wrap_t: TextureWrap::ClampToEdge,
            wrap_r: TextureWrap::ClampToEdge,
        }
    }

    pub const fn uses_mipmaps(&self) -> bool {
        self.min_filter.uses_mipmaps()
    }

    pub const fn is_compatible(&self, texture: &TextureConfig) -> bool {
        !self.uses_mipmaps() || texture.generate_mipmaps
    }
}

impl From<TextureConfig> for SamplerConfig {
    fn from(config: TextureConfig) -> Self {
        Self {
            min_filter: config.min_filter,
            mag_filter: config.mag_filter,
            wrap_s: config.wrap_s,
            wrap_t: config.wrap_t,
            wrap_r: TextureWrap::Repeat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_uses_mipmaps() {
        assert!(SamplerConfig::default().uses_mipmaps());
    }

    #[test]
    fn nearest_without_mipmaps() {
        assert!(!SamplerConfig::nearest().uses_mipmaps());
    }

    #[test]
    fn linear_without_mipmaps() {
        assert!(!SamplerConfig::linear().uses_mipmaps());
    }

    #[test]
    fn pixel_art_config() {
        let config = SamplerConfig::pixel_art();

        assert_eq!(config.min_filter, TextureMinFilter::Nearest,);

        assert_eq!(config.wrap_s, TextureWrap::ClampToEdge,);
    }

    #[test]
    fn incompatible_mipmaps() {
        assert!(!SamplerConfig::default().is_compatible(&TextureConfig::pixel_art()));
    }

    #[test]
    fn compatible_mipmaps() {
        assert!(SamplerConfig::default().is_compatible(&TextureConfig::default()));
    }

    #[test]
    fn compatible_without_mipmaps() {
        assert!(SamplerConfig::linear().is_compatible(&TextureConfig::pixel_art()));
    }

    #[test]
    fn texture_config_conversion() {
        let texture = TextureConfig::pixel_art();
        let sampler = SamplerConfig::from(texture);

        assert_eq!(sampler.min_filter, texture.min_filter);
        assert_eq!(sampler.mag_filter, texture.mag_filter);
        assert_eq!(sampler.wrap_s, texture.wrap_s);
        assert_eq!(sampler.wrap_t, texture.wrap_t);
    }
}
