use crate::{
    EngineError, EngineResult,
    graphics::{
        materials::{MaterialId, MaterialTexture},
        samplers::SamplerId,
        shaders::UniformValue,
        textures::TextureId,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(in super::super) fn validate_material_texture(
        &self,
        binding: MaterialTexture,
    ) -> EngineResult<()> {
        self.validate_texture_unit(binding.unit)?;

        if self.textures.get(binding.texture).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if let Some(sampler) = binding.sampler {
            self.validate_texture_sampler(binding.texture, sampler)?;
        }

        Ok(())
    }

    pub(crate) fn set_material_texture(
        &mut self,
        id: MaterialId,
        name: &str,
        texture: TextureId,
        sampler: Option<SamplerId>,
        unit: u32,
    ) -> EngineResult<()> {
        let binding = MaterialTexture::new(texture, sampler, unit);

        self.validate_material_texture(binding)?;

        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if material.uniform(name).is_some() {
            return Err(EngineError::MaterialParameterConflict {
                name: name.to_owned(),
            });
        }

        for (existing_name, existing_binding) in material.textures() {
            if existing_name != name && existing_binding.unit == unit {
                return Err(EngineError::MaterialTextureUnitConflict { unit });
            }
        }

        let shader_id = material.shader();

        let shader = self
            .shaders
            .get_mut(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.validate_uniform_value(&self.gl, name, &UniformValue::Int(unit as i32))?;

        let material = self
            .materials
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        material.set_texture(name.to_owned(), binding);

        Ok(())
    }

    pub(crate) fn material_texture(
        &self,
        id: MaterialId,
        name: &str,
    ) -> EngineResult<Option<MaterialTexture>> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.texture(name).copied())
    }

    pub(crate) fn remove_material_texture(
        &mut self,
        id: MaterialId,
        name: &str,
    ) -> EngineResult<Option<MaterialTexture>> {
        let material = self
            .materials
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.remove_texture(name))
    }

    pub(crate) fn material_texture_count(&self, id: MaterialId) -> EngineResult<usize> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.textures().len())
    }
}
