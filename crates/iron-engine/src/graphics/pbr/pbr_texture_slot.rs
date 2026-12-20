use crate::TextureFormat;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PbrTextureSlot {
    Albedo = 0,
    Metallic = 1,
    Roughness = 2,
    Normal = 3,
    AmbientOcclusion = 4,
    Emissive = 5,
}

impl PbrTextureSlot {
    pub const COUNT: usize = 6;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Albedo,
        Self::Metallic,
        Self::Roughness,
        Self::Normal,
        Self::AmbientOcclusion,
        Self::Emissive,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn texture_unit(self) -> u32 {
        self as u32
    }

    pub const fn uniform_name(self) -> &'static str {
        match self {
            Self::Albedo => "uAlbedoMap",
            Self::Metallic => "uMetallicMap",
            Self::Roughness => "uRoughnessMap",
            Self::Normal => "uNormalMap",
            Self::AmbientOcclusion => "uAmbientOcclusionMap",
            Self::Emissive => "uEmissiveMap",
        }
    }

    pub const fn enabled_uniform_name(self) -> &'static str {
        match self {
            Self::Albedo => "uHasAlbedoMap",
            Self::Metallic => "uHasMetallicMap",
            Self::Roughness => "uHasRoughnessMap",
            Self::Normal => "uHasNormalMap",
            Self::AmbientOcclusion => "uHasAmbientOcclusionMap",
            Self::Emissive => "uHasEmissiveMap",
        }
    }

    pub const fn is_color(self) -> bool {
        matches!(self, Self::Albedo | Self::Emissive)
    }

    pub const fn preferred_format(self) -> TextureFormat {
        match self {
            Self::Albedo => TextureFormat::Srgb8Alpha8,
            Self::Metallic => TextureFormat::R8,
            Self::Roughness => TextureFormat::R8,
            Self::Normal => TextureFormat::Rgb8,
            Self::AmbientOcclusion => TextureFormat::R8,
            Self::Emissive => TextureFormat::Srgb8,
        }
    }

    pub const fn supports_format(self, format: TextureFormat) -> bool {
        match self {
            Self::Albedo | Self::Emissive => matches!(
                format,
                TextureFormat::Rgb8
                    | TextureFormat::Rgba8
                    | TextureFormat::Srgb8
                    | TextureFormat::Srgb8Alpha8
            ),

            Self::Normal => matches!(format, TextureFormat::Rgb8 | TextureFormat::Rgba8),

            Self::Metallic | Self::Roughness | Self::AmbientOcclusion => matches!(
                format,
                TextureFormat::R8 | TextureFormat::Rg8 | TextureFormat::Rgb8 | TextureFormat::Rgba8
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_indices() {
        for (index, slot) in PbrTextureSlot::ALL.into_iter().enumerate() {
            assert_eq!(slot.index(), index);
        }
    }

    #[test]
    fn texture_units() {
        for slot in PbrTextureSlot::ALL {
            assert_eq!(slot.texture_unit(), slot.index() as u32);
        }
    }

    #[test]
    fn color_slots() {
        assert!(PbrTextureSlot::Albedo.is_color());
        assert!(PbrTextureSlot::Emissive.is_color());
        assert!(!PbrTextureSlot::Normal.is_color());
        assert!(!PbrTextureSlot::Metallic.is_color());
    }

    #[test]
    fn preferred_formats_are_supported() {
        for slot in PbrTextureSlot::ALL {
            assert!(slot.supports_format(slot.preferred_format()));
        }
    }

    #[test]
    fn reject_srgb_normal_map() {
        assert!(!PbrTextureSlot::Normal.supports_format(TextureFormat::Srgb8));
    }

    #[test]
    fn reject_srgb_roughness_map() {
        assert!(!PbrTextureSlot::Roughness.supports_format(TextureFormat::Srgb8));
    }

    #[test]
    fn reject_single_channel_normal_map() {
        assert!(!PbrTextureSlot::Normal.supports_format(TextureFormat::R8));
    }

    #[test]
    fn unique_uniform_names() {
        let mut names = std::collections::HashSet::new();

        for slot in PbrTextureSlot::ALL {
            assert!(names.insert(slot.uniform_name()));
            assert!(names.insert(slot.enabled_uniform_name()));
        }
    }
}
