use glow::HasContext;

use crate::{
    EngineError, EngineResult,
    graphics::{
        samplers::{Sampler, SamplerConfig, SamplerId},
        textures::TextureId,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_sampler(&mut self, config: SamplerConfig) -> EngineResult<SamplerId> {
        let sampler = Sampler::new(&self.gl, config)?;

        self.profiler.record_resource_creation();
        Ok(self.samplers.insert(sampler))
    }

    pub(crate) fn sampler_config(&self, id: SamplerId) -> EngineResult<SamplerConfig> {
        let sampler = self
            .samplers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(sampler.config())
    }

    pub(in super::super) fn validate_texture_sampler(
        &self,
        texture_id: TextureId,
        sampler_id: SamplerId,
    ) -> EngineResult<()> {
        let texture = self
            .textures
            .get(texture_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let sampler = self
            .samplers
            .get(sampler_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if !sampler.config().is_compatible(&texture.config()) {
            return Err(EngineError::IncompatibleTextureSampler);
        }

        Ok(())
    }

    pub(crate) fn bind_sampler(&mut self, id: SamplerId, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.samplers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if let Some(texture_id) = self.texture_bindings[unit as usize] {
            self.validate_texture_sampler(texture_id, id)?;
        }

        if self.sampler_bindings[unit as usize] == Some(id) {
            return Ok(());
        }

        self.check_gl_error()?;

        let sampler = self
            .samplers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        sampler.bind(&self.gl, unit);

        self.check_gl_error()?;

        self.sampler_bindings[unit as usize] = Some(id);

        Ok(())
    }

    pub(crate) fn unbind_sampler(&mut self, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.sampler_bindings[unit as usize].is_none() {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_sampler(unit, None);
        }

        self.check_gl_error()?;

        self.sampler_bindings[unit as usize] = None;

        Ok(())
    }

    pub(in super::super) fn destroy_sampler(&mut self, id: SamplerId) -> EngineResult<()> {
        if self.samplers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if self
            .materials
            .values()
            .any(|material| material.uses_sampler(id))
        {
            return Err(EngineError::ResourceInUse);
        }

        self.check_gl_error()?;

        let sampler = self
            .samplers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        sampler.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        for binding in &mut self.sampler_bindings {
            if *binding == Some(id) {
                *binding = None;
            }
        }

        self.check_gl_error()
    }

    pub(crate) fn delete_sampler(&mut self, id: SamplerId) -> EngineResult<()> {
        if self.assets.samplers.contains(id) {
            return Err(EngineError::AssetManagedResource);
        }

        self.destroy_sampler(id)
    }

    pub(crate) fn bind_texture_with_sampler(
        &mut self,
        texture: TextureId,
        sampler: SamplerId,
        unit: u32,
    ) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;
        self.validate_texture_sampler(texture, sampler)?;

        if self.texture_bindings[unit as usize] == Some(texture)
            && self.sampler_bindings[unit as usize] == Some(sampler)
        {
            return Ok(());
        }

        if let Some(current_sampler) = self.sampler_bindings[unit as usize]
            && self
                .validate_texture_sampler(texture, current_sampler)
                .is_err()
        {
            self.unbind_sampler(unit)?;
        }

        self.bind_texture(texture, unit)?;
        self.bind_sampler(sampler, unit)?;

        Ok(())
    }
}
