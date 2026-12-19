#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    R8,
    Rg8,
    Rgb8,
    Rgba8,
    Srgb8,
    Srgb8Alpha8,
    Depth16,
    Depth24,
    Depth32F,
}

impl TextureFormat {
    pub const fn channels(self) -> usize {
        match self {
            Self::R8 | Self::Depth16 | Self::Depth24 | Self::Depth32F => 1,
            Self::Rg8 => 2,
            Self::Rgb8 | Self::Srgb8 => 3,
            Self::Rgba8 | Self::Srgb8Alpha8 => 4,
        }
    }

    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Depth16 => 2,
            Self::Depth24 | Self::Depth32F => 4,
            _ => self.channels(),
        }
    }

    pub const fn is_srgb(self) -> bool {
        matches!(self, Self::Srgb8 | Self::Srgb8Alpha8)
    }

    pub const fn has_alpha(self) -> bool {
        matches!(self, Self::Rgba8 | Self::Srgb8Alpha8)
    }

    pub const fn is_depth(self) -> bool {
        matches!(self, Self::Depth16 | Self::Depth24 | Self::Depth32F)
    }

    pub const fn is_color(self) -> bool {
        !self.is_depth()
    }

    pub fn data_size(self, width: u32, height: u32) -> Option<usize> {
        (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(self.bytes_per_pixel())
    }

    pub(crate) const fn internal_format(self) -> i32 {
        match self {
            Self::R8 => glow::R8 as i32,
            Self::Rg8 => glow::RG8 as i32,
            Self::Rgb8 => glow::RGB8 as i32,
            Self::Rgba8 => glow::RGBA8 as i32,
            Self::Srgb8 => glow::SRGB8 as i32,
            Self::Srgb8Alpha8 => glow::SRGB8_ALPHA8 as i32,
            Self::Depth16 => glow::DEPTH_COMPONENT16 as i32,
            Self::Depth24 => glow::DEPTH_COMPONENT24 as i32,
            Self::Depth32F => glow::DEPTH_COMPONENT32F as i32,
        }
    }

    pub(crate) const fn pixel_format(self) -> u32 {
        match self {
            Self::R8 => glow::RED,
            Self::Rg8 => glow::RG,
            Self::Rgb8 | Self::Srgb8 => glow::RGB,
            Self::Rgba8 | Self::Srgb8Alpha8 => glow::RGBA,
            Self::Depth16 | Self::Depth24 | Self::Depth32F => glow::DEPTH_COMPONENT,
        }
    }

    pub(crate) const fn pixel_type(self) -> u32 {
        match self {
            Self::Depth16 => glow::UNSIGNED_SHORT,
            Self::Depth24 => glow::UNSIGNED_INT,
            Self::Depth32F => glow::FLOAT,
            _ => glow::UNSIGNED_BYTE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_counts() {
        assert_eq!(TextureFormat::R8.channels(), 1);
        assert_eq!(TextureFormat::Rg8.channels(), 2);
        assert_eq!(TextureFormat::Rgb8.channels(), 3);
        assert_eq!(TextureFormat::Rgba8.channels(), 4);
        assert_eq!(TextureFormat::Srgb8.channels(), 3);
        assert_eq!(TextureFormat::Srgb8Alpha8.channels(), 4);
    }

    #[test]
    fn data_size() {
        assert_eq!(TextureFormat::Rgba8.data_size(256, 256), Some(262144));
    }

    #[test]
    fn data_size_overflow() {
        assert_eq!(TextureFormat::Rgba8.data_size(u32::MAX, u32::MAX), None);
    }

    #[test]
    fn srgb_formats() {
        assert!(TextureFormat::Srgb8.is_srgb());
        assert!(TextureFormat::Srgb8Alpha8.is_srgb());
        assert!(!TextureFormat::Rgba8.is_srgb());
    }

    #[test]
    fn alpha_formats() {
        assert!(TextureFormat::Rgba8.has_alpha());
        assert!(TextureFormat::Srgb8Alpha8.has_alpha());
        assert!(!TextureFormat::Rgb8.has_alpha());
    }

    #[test]
    fn depth_formats() {
        assert!(TextureFormat::Depth16.is_depth());
        assert!(TextureFormat::Depth24.is_depth());
        assert!(TextureFormat::Depth32F.is_depth());
        assert!(!TextureFormat::Rgba8.is_depth());
    }

    #[test]
    fn depth_channel_counts() {
        assert_eq!(TextureFormat::Depth16.channels(), 1);
        assert_eq!(TextureFormat::Depth24.channels(), 1);
        assert_eq!(TextureFormat::Depth32F.channels(), 1);
    }

    #[test]
    fn depth_bytes_per_pixel() {
        assert_eq!(TextureFormat::Depth16.bytes_per_pixel(), 2);
        assert_eq!(TextureFormat::Depth24.bytes_per_pixel(), 4);
        assert_eq!(TextureFormat::Depth32F.bytes_per_pixel(), 4);
    }

    #[test]
    fn depth_data_size() {
        assert_eq!(
            TextureFormat::Depth32F.data_size(2048, 2048),
            Some(16777216),
        );
    }

    #[test]
    fn depth_pixel_types() {
        assert_eq!(TextureFormat::Depth16.pixel_type(), glow::UNSIGNED_SHORT);
        assert_eq!(TextureFormat::Depth24.pixel_type(), glow::UNSIGNED_INT);
        assert_eq!(TextureFormat::Depth32F.pixel_type(), glow::FLOAT);
    }

    #[test]
    fn color_formats() {
        assert!(TextureFormat::Rgba8.is_color());
        assert!(!TextureFormat::Depth32F.is_color());
    }
}
