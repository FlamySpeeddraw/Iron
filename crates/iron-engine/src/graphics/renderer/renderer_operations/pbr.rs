use crate::{
    EngineError, EngineResult,
    graphics::{
        materials::MaterialId,
        pbr::{PbrMaterialProperties, PbrMaterialTextures, PbrTextureSlot},
        renderer::{CullMode, RenderState},
        shaders::{ShaderId, UniformValue},
        textures::TextureId,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_pbr_material(
        &mut self,
        shader: ShaderId,
        properties: PbrMaterialProperties,
        textures: PbrMaterialTextures,
    ) -> EngineResult<MaterialId> {
        let id = self.create_material(shader)?;

        let result = (|| {
            self.set_pbr_material_properties(id, properties)?;
            self.set_pbr_material_textures(id, textures)?;
            self.set_pbr_material_normal_strength(id, 1.0)?;
            self.set_pbr_material_tiling(id, [1.0, 1.0])?;

            self.set_material_render_state(
                id,
                RenderState {
                    cull_mode: CullMode::Back,
                    depth_test: true,
                    depth_write: true,
                    ..RenderState::default()
                },
            )?;

            Ok(())
        })();

        match result {
            Ok(()) => Ok(id),
            Err(error) => {
                let _ = self.delete_material(id);
                Err(error)
            }
        }
    }

    fn update_pbr_material<F>(&mut self, id: MaterialId, update: F) -> EngineResult<()>
    where
        F: FnOnce(&mut Self, MaterialId) -> EngineResult<()>,
    {
        let backup = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .clone();

        match update(self, id) {
            Ok(()) => Ok(()),
            Err(error) => {
                let material = self
                    .materials
                    .get_mut(id)
                    .ok_or(EngineError::InvalidGraphicsResource)?;

                *material = backup;

                Err(error)
            }
        }
    }

    pub(crate) fn set_pbr_material_properties(
        &mut self,
        id: MaterialId,
        properties: PbrMaterialProperties,
    ) -> EngineResult<()> {
        if !properties.is_valid() {
            return Err(EngineError::InvalidPbrMaterialProperties);
        }

        let uniforms = [
            (
                "uAlbedoColor",
                UniformValue::Vec3(properties.albedo.to_array()),
            ),
            ("uMetallic", UniformValue::Float(properties.metallic)),
            ("uRoughness", UniformValue::Float(properties.roughness)),
            (
                "uAmbientOcclusion",
                UniformValue::Float(properties.ambient_occlusion),
            ),
            (
                "uEmissiveColor",
                UniformValue::Vec3(properties.emissive.to_array()),
            ),
            (
                "uEmissiveStrength",
                UniformValue::Float(properties.emissive_strength),
            ),
            ("uOpacity", UniformValue::Float(properties.opacity)),
        ];

        self.update_pbr_material(id, |renderer, id| {
            for (name, value) in uniforms {
                renderer.set_material_uniform(id, name, value)?;
            }

            Ok(())
        })
    }

    fn validate_pbr_texture(&self, slot: PbrTextureSlot, texture: TextureId) -> EngineResult<()> {
        let format = self.texture_format(texture)?;

        if !slot.supports_format(format) {
            return Err(EngineError::InvalidPbrTextureFormat);
        }

        Ok(())
    }

    pub(crate) fn set_pbr_material_textures(
        &mut self,
        id: MaterialId,
        textures: PbrMaterialTextures,
    ) -> EngineResult<()> {
        self.update_pbr_material(id, |renderer, id| {
            for slot in PbrTextureSlot::ALL {
                renderer.remove_material_texture(id, slot.uniform_name())?;
            }

            for slot in PbrTextureSlot::ALL {
                let texture = textures.get(slot);

                if let Some(texture) = texture {
                    renderer.validate_pbr_texture(slot, texture)?;

                    renderer.set_material_texture(
                        id,
                        slot.uniform_name(),
                        texture,
                        textures.sampler,
                        slot.texture_unit(),
                    )?;
                }

                renderer.set_material_uniform(
                    id,
                    slot.enabled_uniform_name(),
                    UniformValue::Bool(texture.is_some()),
                )?;
            }

            Ok(())
        })
    }

    pub(crate) fn set_pbr_material_texture(
        &mut self,
        id: MaterialId,
        slot: PbrTextureSlot,
        texture: Option<TextureId>,
        sampler: Option<crate::SamplerId>,
    ) -> EngineResult<()> {
        self.update_pbr_material(id, |renderer, id| {
            if let Some(texture) = texture {
                renderer.validate_pbr_texture(slot, texture)?;

                renderer.set_material_texture(
                    id,
                    slot.uniform_name(),
                    texture,
                    sampler,
                    slot.texture_unit(),
                )?;
            } else {
                renderer.remove_material_texture(id, slot.uniform_name())?;
            }

            renderer.set_material_uniform(
                id,
                slot.enabled_uniform_name(),
                UniformValue::Bool(texture.is_some()),
            )?;

            Ok(())
        })
    }

    pub(crate) fn set_pbr_material_normal_strength(
        &mut self,
        id: MaterialId,
        strength: f32,
    ) -> EngineResult<()> {
        if !strength.is_finite() || strength < 0.0 {
            return Err(EngineError::InvalidPbrNormalStrength);
        }

        self.set_material_uniform(id, "uNormalStrength", UniformValue::Float(strength))
    }

    pub(crate) fn set_pbr_material_tiling(
        &mut self,
        id: MaterialId,
        tiling: [f32; 2],
    ) -> EngineResult<()> {
        if tiling
            .iter()
            .any(|value| !value.is_finite() || *value == 0.0)
        {
            return Err(EngineError::InvalidPbrTiling);
        }

        self.set_material_uniform(id, "uTiling", UniformValue::Vec2(tiling))
    }
}
