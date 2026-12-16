use glow::HasContext;

use crate::{EngineError, EngineResult, graphics::resources::ResourceId};

use super::SamplerConfig;

pub enum SamplerResource {}

pub type SamplerId = ResourceId<SamplerResource>;

pub(crate) struct Sampler {
    sampler: glow::NativeSampler,
    config: SamplerConfig,
}

impl Sampler {
    pub(crate) fn new(gl: &glow::Context, config: SamplerConfig) -> EngineResult<Self> {
        unsafe {
            let previous_error = gl.get_error();

            if previous_error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(previous_error));
            }

            let sampler = gl.create_sampler().map_err(EngineError::SamplerCreation)?;

            gl.sampler_parameter_i32(sampler, glow::TEXTURE_MIN_FILTER, config.min_filter.to_gl());

            gl.sampler_parameter_i32(sampler, glow::TEXTURE_MAG_FILTER, config.mag_filter.to_gl());

            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_S, config.wrap_s.to_gl());

            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_T, config.wrap_t.to_gl());

            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_R, config.wrap_r.to_gl());

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_sampler(sampler);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self { sampler, config })
        }
    }

    pub(crate) fn config(&self) -> SamplerConfig {
        self.config
    }

    pub(crate) fn bind(&self, gl: &glow::Context, unit: u32) {
        unsafe {
            gl.bind_sampler(unit, Some(self.sampler));
        }
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_sampler(self.sampler);
        }
    }
}
