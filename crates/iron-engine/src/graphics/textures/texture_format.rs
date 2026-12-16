#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    R8,
    Rg8,
    Rgb8,
    Rgba8,
    Srgb8,
    Srgb8Alpha8,
}

impl TextureFormat {
    pub const fn channels(self) -> usize {
        match self {
            Self::R8 => 1,
            Self::Rg8 => 2,
            Self::Rgb8 | Self::Srgb8 => 3,
            Self::Rgba8 | Self::Srgb8Alpha8 => 4,
        }
    }

    pub const fn bytes_per_pixel(self) -> usize {
        self.channels()
    }

    pub const fn is_srgb(self) -> bool {
        matches!(self, Self::Srgb8 | Self::Srgb8Alpha8)
    }

    pub const fn has_alpha(self) -> bool {
        matches!(self, Self::Rgba8 | Self::Srgb8Alpha8)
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
        }
    }

    pub(crate) const fn pixel_format(self) -> u32 {
        match self {
            Self::R8 => glow::RED,
            Self::Rg8 => glow::RG,
            Self::Rgb8 | Self::Srgb8 => glow::RGB,
            Self::Rgba8 | Self::Srgb8Alpha8 => glow::RGBA,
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
        assert_eq!(TextureFormat::Rgba8.data_size(256, 256), Some(262144),);
    }

    #[test]
    fn data_size_overflow() {
        assert_eq!(TextureFormat::Rgba8.data_size(u32::MAX, u32::MAX,), None,);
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
}
