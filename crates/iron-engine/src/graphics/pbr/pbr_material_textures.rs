use crate::{SamplerId, TextureId};

use super::PbrTextureSlot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PbrMaterialTextures {
    pub albedo: Option<TextureId>,
    pub metallic: Option<TextureId>,
    pub roughness: Option<TextureId>,
    pub normal: Option<TextureId>,
    pub ambient_occlusion: Option<TextureId>,
    pub emissive: Option<TextureId>,
    pub sampler: Option<SamplerId>,
}

impl PbrMaterialTextures {
    pub const fn new() -> Self {
        Self {
            albedo: None,
            metallic: None,
            roughness: None,
            normal: None,
            ambient_occlusion: None,
            emissive: None,
            sampler: None,
        }
    }

    pub const fn with_albedo(mut self, texture: TextureId) -> Self {
        self.albedo = Some(texture);
        self
    }

    pub const fn with_metallic(mut self, texture: TextureId) -> Self {
        self.metallic = Some(texture);
        self
    }

    pub const fn with_roughness(mut self, texture: TextureId) -> Self {
        self.roughness = Some(texture);
        self
    }

    pub const fn with_normal(mut self, texture: TextureId) -> Self {
        self.normal = Some(texture);
        self
    }

    pub const fn with_ambient_occlusion(mut self, texture: TextureId) -> Self {
        self.ambient_occlusion = Some(texture);
        self
    }

    pub const fn with_emissive(mut self, texture: TextureId) -> Self {
        self.emissive = Some(texture);
        self
    }

    pub const fn with_sampler(mut self, sampler: SamplerId) -> Self {
        self.sampler = Some(sampler);
        self
    }

    pub const fn get(&self, slot: PbrTextureSlot) -> Option<TextureId> {
        match slot {
            PbrTextureSlot::Albedo => self.albedo,
            PbrTextureSlot::Metallic => self.metallic,
            PbrTextureSlot::Roughness => self.roughness,
            PbrTextureSlot::Normal => self.normal,
            PbrTextureSlot::AmbientOcclusion => self.ambient_occlusion,
            PbrTextureSlot::Emissive => self.emissive,
        }
    }

    pub fn set(&mut self, slot: PbrTextureSlot, texture: Option<TextureId>) -> Option<TextureId> {
        let target = match slot {
            PbrTextureSlot::Albedo => &mut self.albedo,
            PbrTextureSlot::Metallic => &mut self.metallic,
            PbrTextureSlot::Roughness => &mut self.roughness,
            PbrTextureSlot::Normal => &mut self.normal,
            PbrTextureSlot::AmbientOcclusion => &mut self.ambient_occlusion,
            PbrTextureSlot::Emissive => &mut self.emissive,
        };

        std::mem::replace(target, texture)
    }

    pub fn remove(&mut self, slot: PbrTextureSlot) -> Option<TextureId> {
        self.set(slot, None)
    }

    pub const fn has(&self, slot: PbrTextureSlot) -> bool {
        self.get(slot).is_some()
    }

    pub fn iter(&self) -> impl Iterator<Item = (PbrTextureSlot, TextureId)> + '_ {
        PbrTextureSlot::ALL
            .into_iter()
            .filter_map(|slot| self.get(slot).map(|texture| (slot, texture)))
    }

    pub fn texture_count(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.texture_count() == 0
    }

    pub fn is_complete(&self) -> bool {
        self.texture_count() == PbrTextureSlot::COUNT
    }

    pub fn uses_texture(&self, texture: TextureId) -> bool {
        self.iter().any(|(_, id)| id == texture)
    }

    pub fn uses_sampler(&self, sampler: SamplerId) -> bool {
        self.sampler == Some(sampler)
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_textures_are_empty() {
        let textures = PbrMaterialTextures::default();

        assert!(textures.is_empty());
        assert_eq!(textures.texture_count(), 0);
        assert!(textures.sampler.is_none());
    }

    #[test]
    fn default_matches_new() {
        assert_eq!(PbrMaterialTextures::default(), PbrMaterialTextures::new());
    }

    #[test]
    fn all_slots_are_empty() {
        let textures = PbrMaterialTextures::new();

        for slot in PbrTextureSlot::ALL {
            assert!(!textures.has(slot));
            assert!(textures.get(slot).is_none());
        }
    }

    #[test]
    fn empty_iterator() {
        let textures = PbrMaterialTextures::new();

        assert_eq!(textures.iter().count(), 0);
    }

    #[test]
    fn empty_textures_are_not_complete() {
        assert!(!PbrMaterialTextures::new().is_complete());
    }

    #[test]
    fn remove_empty_slot() {
        let mut textures = PbrMaterialTextures::new();

        assert!(textures.remove(PbrTextureSlot::Albedo).is_none());
    }

    #[test]
    fn clear_textures() {
        let mut textures = PbrMaterialTextures::new();

        textures.clear();

        assert_eq!(textures, PbrMaterialTextures::default());
    }
}
