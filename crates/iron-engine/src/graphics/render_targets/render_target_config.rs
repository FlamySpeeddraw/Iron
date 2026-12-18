use crate::{RenderbufferFormat, TextureConfig, TextureFormat};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderTargetConfig {
    pub width: u32,
    pub height: u32,
    pub color_format: TextureFormat,
    pub texture_config: TextureConfig,
    pub depth_format: Option<RenderbufferFormat>,
}

impl RenderTargetConfig {
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            color_format: TextureFormat::Rgba8,
            texture_config: TextureConfig::render_target(),
            depth_format: Some(RenderbufferFormat::Depth24),
        }
    }

    pub const fn color_only(width: u32, height: u32) -> Self {
        Self {
            depth_format: None,
            ..Self::new(width, height)
        }
    }

    pub const fn with_size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;

        self
    }

    pub const fn with_color_format(mut self, format: TextureFormat) -> Self {
        self.color_format = format;

        self
    }

    pub const fn with_depth_format(mut self, format: RenderbufferFormat) -> Self {
        self.depth_format = Some(format);

        self
    }

    pub const fn without_depth(mut self) -> Self {
        self.depth_format = None;

        self
    }

    pub const fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub const fn has_depth(&self) -> bool {
        self.depth_format.is_some()
    }

    pub fn aspect_ratio(&self) -> f32 {
        if self.height == 0 {
            return 1.0;
        }

        self.width as f32 / self.height as f32
    }

    pub const fn is_valid(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.width <= i32::MAX as u32
            && self.height <= i32::MAX as u32
            && self.texture_config.is_valid()
            && !self.texture_config.generate_mipmaps
    }
}

impl Default for RenderTargetConfig {
    fn default() -> Self {
        Self::new(1280, 720)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let config = RenderTargetConfig::default();

        assert_eq!(config.size(), (1280, 720));
        assert_eq!(config.color_format, TextureFormat::Rgba8);
        assert!(config.has_depth());
        assert!(config.is_valid());
    }

    #[test]
    fn valid_config() {
        assert!(RenderTargetConfig::new(512, 512).is_valid());
    }

    #[test]
    fn reject_zero_width() {
        assert!(!RenderTargetConfig::new(0, 512).is_valid());
    }

    #[test]
    fn reject_zero_height() {
        assert!(!RenderTargetConfig::new(512, 0).is_valid());
    }

    #[test]
    fn reject_oversized_dimensions() {
        assert!(!RenderTargetConfig::new(u32::MAX, 512,).is_valid());
    }

    #[test]
    fn color_only_config() {
        let config = RenderTargetConfig::color_only(512, 512);

        assert!(!config.has_depth());
        assert!(config.is_valid());
    }

    #[test]
    fn resized_config() {
        let config = RenderTargetConfig::new(1280, 720).with_size(640, 360);

        assert_eq!(config.size(), (640, 360));
        assert!(config.has_depth());
    }

    #[test]
    fn aspect_ratio() {
        let config = RenderTargetConfig::new(1920, 1080);

        assert!((config.aspect_ratio() - 16.0 / 9.0).abs() < 0.00001);
    }

    #[test]
    fn reject_mipmaps() {
        let config = RenderTargetConfig {
            texture_config: TextureConfig::default(),
            ..RenderTargetConfig::new(512, 512)
        };

        assert!(!config.is_valid());
    }

    #[test]
    fn custom_depth_format() {
        let config = RenderTargetConfig::new(512, 512)
            .with_depth_format(RenderbufferFormat::Depth24Stencil8);

        assert_eq!(
            config.depth_format,
            Some(RenderbufferFormat::Depth24Stencil8),
        );
    }
}
