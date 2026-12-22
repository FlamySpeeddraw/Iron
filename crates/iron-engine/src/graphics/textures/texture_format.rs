#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    R8,
    Rg8,
    Rgb8,
    Rgba8,
    Srgb8,
    Srgb8Alpha8,
    R16F,
    Rg16F,
    Rgb16F,
    Rgba16F,
    R32F,
    Rg32F,
    Rgb32F,
    Rgba32F,
    Depth16,
    Depth24,
    Depth32F,
}

impl TextureFormat {
    pub const fn channels(self) -> usize {
        match self {
            Self::R8 | Self::R16F | Self::R32F | Self::Depth16 | Self::Depth24 | Self::Depth32F => {
                1
            }

            Self::Rg8 | Self::Rg16F | Self::Rg32F => 2,

            Self::Rgb8 | Self::Srgb8 | Self::Rgb16F | Self::Rgb32F => 3,

            Self::Rgba8 | Self::Srgb8Alpha8 | Self::Rgba16F | Self::Rgba32F => 4,
        }
    }

    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Depth16 => 2,

            Self::Depth24 | Self::Depth32F => 4,

            Self::R16F | Self::Rg16F | Self::Rgb16F | Self::Rgba16F => self.channels() * 2,

            Self::R32F | Self::Rg32F | Self::Rgb32F | Self::Rgba32F => self.channels() * 4,

            _ => self.channels(),
        }
    }

    pub const fn upload_bytes_per_pixel(self) -> usize {
        if self.is_hdr() {
            self.channels() * 4
        } else {
            self.bytes_per_pixel()
        }
    }

    pub const fn is_srgb(self) -> bool {
        matches!(self, Self::Srgb8 | Self::Srgb8Alpha8)
    }

    pub const fn has_alpha(self) -> bool {
        matches!(
            self,
            Self::Rgba8 | Self::Srgb8Alpha8 | Self::Rgba16F | Self::Rgba32F
        )
    }

    pub const fn is_depth(self) -> bool {
        matches!(self, Self::Depth16 | Self::Depth24 | Self::Depth32F)
    }

    pub const fn is_color(self) -> bool {
        !self.is_depth()
    }

    pub const fn is_hdr(self) -> bool {
        matches!(
            self,
            Self::R16F
                | Self::Rg16F
                | Self::Rgb16F
                | Self::Rgba16F
                | Self::R32F
                | Self::Rg32F
                | Self::Rgb32F
                | Self::Rgba32F
        )
    }

    pub fn data_size(self, width: u32, height: u32) -> Option<usize> {
        (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(self.bytes_per_pixel())
    }

    pub fn upload_data_size(self, width: u32, height: u32) -> Option<usize> {
        (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(self.upload_bytes_per_pixel())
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
    }

    #[test]
    fn hdr_channel_counts() {
        assert_eq!(TextureFormat::R16F.channels(), 1);
        assert_eq!(TextureFormat::Rg16F.channels(), 2);
        assert_eq!(TextureFormat::Rgb16F.channels(), 3);
        assert_eq!(TextureFormat::Rgba16F.channels(), 4);
    }

    #[test]
    fn hdr_storage_size() {
        assert_eq!(TextureFormat::Rgb16F.bytes_per_pixel(), 6);
        assert_eq!(TextureFormat::Rgba16F.bytes_per_pixel(), 8);
        assert_eq!(TextureFormat::Rgb32F.bytes_per_pixel(), 12);
        assert_eq!(TextureFormat::Rgba32F.bytes_per_pixel(), 16);
    }

    #[test]
    fn hdr_upload_size() {
        assert_eq!(TextureFormat::Rgb16F.upload_bytes_per_pixel(), 12);
        assert_eq!(TextureFormat::Rgba16F.upload_bytes_per_pixel(), 16);
    }

    #[test]
    fn depth_formats() {
        assert!(TextureFormat::Depth16.is_depth());
        assert!(TextureFormat::Depth24.is_depth());
        assert!(TextureFormat::Depth32F.is_depth());
        assert!(!TextureFormat::Rgb16F.is_depth());
    }

    #[test]
    fn depth_storage_size() {
        assert_eq!(TextureFormat::Depth16.bytes_per_pixel(), 2);
        assert_eq!(TextureFormat::Depth24.bytes_per_pixel(), 4);
        assert_eq!(TextureFormat::Depth32F.bytes_per_pixel(), 4);
    }

    #[test]
    fn srgb_formats() {
        assert!(TextureFormat::Srgb8.is_srgb());
        assert!(TextureFormat::Srgb8Alpha8.is_srgb());
        assert!(!TextureFormat::Rgb16F.is_srgb());
    }

    #[test]
    fn alpha_formats() {
        assert!(TextureFormat::Rgba8.has_alpha());
        assert!(TextureFormat::Rgba16F.has_alpha());
        assert!(TextureFormat::Rgba32F.has_alpha());
        assert!(!TextureFormat::Rgb16F.has_alpha());
    }

    #[test]
    fn storage_size() {
        assert_eq!(TextureFormat::Rgba16F.data_size(512, 512), Some(2097152),);
    }

    #[test]
    fn upload_size() {
        assert_eq!(
            TextureFormat::Rgba16F.upload_data_size(512, 512),
            Some(4194304),
        );
    }

    #[test]
    fn data_size_overflow() {
        assert_eq!(TextureFormat::Rgba32F.data_size(u32::MAX, u32::MAX), None,);
    }
}
