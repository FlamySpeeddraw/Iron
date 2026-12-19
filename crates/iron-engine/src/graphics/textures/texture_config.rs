#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureMinFilter {
    Nearest,
    Linear,
    NearestMipmapNearest,
    LinearMipmapNearest,
    NearestMipmapLinear,
    LinearMipmapLinear,
}

impl TextureMinFilter {
    pub const fn uses_mipmaps(self) -> bool {
        !matches!(self, Self::Nearest | Self::Linear)
    }

    pub(crate) const fn to_gl(self) -> i32 {
        match self {
            Self::Nearest => glow::NEAREST as i32,
            Self::Linear => glow::LINEAR as i32,
            Self::NearestMipmapNearest => glow::NEAREST_MIPMAP_NEAREST as i32,
            Self::LinearMipmapNearest => glow::LINEAR_MIPMAP_NEAREST as i32,
            Self::NearestMipmapLinear => glow::NEAREST_MIPMAP_LINEAR as i32,
            Self::LinearMipmapLinear => glow::LINEAR_MIPMAP_LINEAR as i32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureMagFilter {
    Nearest,
    Linear,
}

impl TextureMagFilter {
    pub(crate) const fn to_gl(self) -> i32 {
        match self {
            Self::Nearest => glow::NEAREST as i32,
            Self::Linear => glow::LINEAR as i32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureWrap {
    Repeat,
    MirroredRepeat,
    ClampToEdge,
}

impl TextureWrap {
    pub(crate) const fn to_gl(self) -> i32 {
        match self {
            Self::Repeat => glow::REPEAT as i32,
            Self::MirroredRepeat => glow::MIRRORED_REPEAT as i32,
            Self::ClampToEdge => glow::CLAMP_TO_EDGE as i32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureConfig {
    pub min_filter: TextureMinFilter,
    pub mag_filter: TextureMagFilter,
    pub wrap_s: TextureWrap,
    pub wrap_t: TextureWrap,
    pub generate_mipmaps: bool,
}

impl Default for TextureConfig {
    fn default() -> Self {
        Self {
            min_filter: TextureMinFilter::LinearMipmapLinear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::Repeat,
            wrap_t: TextureWrap::Repeat,
            generate_mipmaps: true,
        }
    }
}

impl TextureConfig {
    pub const fn pixel_art() -> Self {
        Self {
            min_filter: TextureMinFilter::Nearest,
            mag_filter: TextureMagFilter::Nearest,
            wrap_s: TextureWrap::ClampToEdge,
            wrap_t: TextureWrap::ClampToEdge,
            generate_mipmaps: false,
        }
    }

    pub fn shadow_map() -> Self {
        Self::pixel_art()
    }

    pub const fn is_valid(&self) -> bool {
        self.generate_mipmaps || !self.min_filter.uses_mipmaps()
    }

    pub const fn cubemap() -> Self {
        Self {
            min_filter: TextureMinFilter::Linear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::ClampToEdge,
            wrap_t: TextureWrap::ClampToEdge,
            generate_mipmaps: false,
        }
    }

    pub const fn cubemap_mipmap() -> Self {
        Self {
            min_filter: TextureMinFilter::LinearMipmapLinear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::ClampToEdge,
            wrap_t: TextureWrap::ClampToEdge,
            generate_mipmaps: true,
        }
    }

    pub const fn render_target() -> Self {
        Self {
            min_filter: TextureMinFilter::Linear,
            mag_filter: TextureMagFilter::Linear,
            wrap_s: TextureWrap::ClampToEdge,
            wrap_t: TextureWrap::ClampToEdge,
            generate_mipmaps: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        assert!(TextureConfig::default().is_valid());
    }

    #[test]
    fn pixel_art_config() {
        let config = TextureConfig::pixel_art();

        assert!(config.is_valid());
        assert!(!config.generate_mipmaps);
        assert_eq!(config.mag_filter, TextureMagFilter::Nearest,);
    }

    #[test]
    fn missing_mipmaps() {
        let config = TextureConfig {
            generate_mipmaps: false,
            ..TextureConfig::default()
        };

        assert!(!config.is_valid());
    }

    #[test]
    fn linear_without_mipmaps() {
        let config = TextureConfig {
            min_filter: TextureMinFilter::Linear,
            generate_mipmaps: false,
            ..TextureConfig::default()
        };

        assert!(config.is_valid());
    }
}
