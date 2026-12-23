use super::{EngineResult, err};
use crate::Material;

#[derive(Debug, Clone, Copy)]
pub struct TextureSlot {
    pub texture: usize,
    pub tex_coord: u32,
}
impl From<gltf::texture::Info<'_>> for TextureSlot {
    fn from(info: gltf::texture::Info<'_>) -> Self {
        Self {
            texture: info.texture().index(),
            tex_coord: info.tex_coord(),
        }
    }
}

#[derive(Debug)]
pub struct ImportedMaterial {
    pub name: Option<String>,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
    pub base_color_map: Option<TextureSlot>,
    pub metallic_roughness_map: Option<TextureSlot>,
    pub normal_map: Option<TextureSlot>,
    pub normal_scale: f32,
    pub occlusion_map: Option<TextureSlot>,
    pub occlusion_strength: f32,
    pub emissive_map: Option<TextureSlot>,
    pub alpha_mode: gltf::material::AlphaMode,
    pub alpha_cutoff: f32,
    pub double_sided: bool,
}
impl ImportedMaterial {
    pub(super) fn read(m: gltf::Material<'_>) -> EngineResult<Self> {
        let pbr = m.pbr_metallic_roughness();
        let normal = m.normal_texture();
        let occlusion = m.occlusion_texture();
        let result = Self {
            name: m.name().map(str::to_owned),
            base_color: pbr.base_color_factor(),
            metallic: pbr.metallic_factor(),
            roughness: pbr.roughness_factor(),
            emissive: m.emissive_factor(),
            base_color_map: pbr.base_color_texture().map(Into::into),
            metallic_roughness_map: pbr.metallic_roughness_texture().map(Into::into),
            normal_scale: normal.as_ref().map_or(1., |n| n.scale()),
            normal_map: normal.map(|n| TextureSlot {
                texture: n.texture().index(),
                tex_coord: n.tex_coord(),
            }),
            occlusion_strength: occlusion.as_ref().map_or(1., |o| o.strength()),
            occlusion_map: occlusion.map(|o| TextureSlot {
                texture: o.texture().index(),
                tex_coord: o.tex_coord(),
            }),
            emissive_map: m.emissive_texture().map(Into::into),
            alpha_mode: m.alpha_mode(),
            alpha_cutoff: m.alpha_cutoff().unwrap_or(0.5),
            double_sided: m.double_sided(),
        };
        if result
            .base_color
            .into_iter()
            .chain(result.emissive)
            .chain([result.metallic, result.roughness, result.occlusion_strength])
            .any(|v| !(0.0..=1.).contains(&v))
            || !result.normal_scale.is_finite()
            || !result.alpha_cutoff.is_finite()
            || result.alpha_cutoff < 0.
        {
            return Err(err("Invalid glTF material factors"));
        }
        Ok(result)
    }
    pub fn factors(&self) -> Material {
        let [r, g, b, _] = self.base_color;
        Material {
            albedo: [r, g, b],
            metallic: self.metallic,
            roughness: self.roughness,
            emission: self.emissive.into_iter().fold(0., f32::max),
        }
    }
}
