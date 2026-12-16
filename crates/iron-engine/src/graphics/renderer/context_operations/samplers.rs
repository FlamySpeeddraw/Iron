use crate::{
    EngineResult,
    graphics::{
        samplers::{SamplerConfig, SamplerId},
        textures::TextureId,
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_sampler(&mut self, config: SamplerConfig) -> EngineResult<SamplerId> {
        self.ensure_current();

        self.renderer.create_sampler(config)
    }

    pub fn sampler_config(&self, id: SamplerId) -> EngineResult<SamplerConfig> {
        self.renderer.sampler_config(id)
    }

    pub fn bind_sampler(&mut self, id: SamplerId, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_sampler(id, unit)
    }

    pub fn unbind_sampler(&mut self, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_sampler(unit)
    }

    pub fn delete_sampler(&mut self, id: SamplerId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_sampler(id)
    }

    pub fn bind_texture_with_sampler(
        &mut self,
        texture: TextureId,
        sampler: SamplerId,
        unit: u32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer
            .bind_texture_with_sampler(texture, sampler, unit)
    }
}
