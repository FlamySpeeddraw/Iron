use crate::{EngineError, EngineResult, ShaderId, UniformValue, graphics::shaders::UniformArray};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn has_uniform(&mut self, shader_id: ShaderId, name: &str) -> EngineResult<bool> {
        let shader = self
            .shaders
            .get_mut(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.has_uniform(&self.gl, name)
    }

    pub(crate) fn set_uniform(
        &mut self,
        shader_id: ShaderId,
        name: &str,
        value: UniformValue,
    ) -> EngineResult<()> {
        let location = {
            let shader = self
                .shaders
                .get_mut(shader_id)
                .ok_or(EngineError::InvalidGraphicsResource)?;
            let location = shader.prepare_uniform(&self.gl, name, &value)?;

            if shader.is_uniform_value_cached(&location, &value) {
                return Ok(());
            }

            location
        };

        self.check_gl_error()?;
        self.bind_shader(shader_id)?;

        value.upload(&self.gl, &location);

        let result = self.check_gl_error();

        let shader = self
            .shaders
            .get_mut(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if let Err(error) = result {
            shader.invalidate_uniform_values();

            return Err(error);
        }

        shader.cache_uniform_value(location, value);

        Ok(())
    }

    pub(crate) fn set_uniform_array(
        &mut self,
        shader_id: ShaderId,
        name: &str,
        values: UniformArray<'_>,
    ) -> EngineResult<()> {
        let location = {
            let shader = self
                .shaders
                .get_mut(shader_id)
                .ok_or(EngineError::InvalidGraphicsResource)?;

            shader.prepare_uniform_array(&self.gl, name, &values)?
        };

        self.check_gl_error()?;
        self.bind_shader(shader_id)?;

        values.upload(&self.gl, &location);

        let result = self.check_gl_error();
        let shader = self
            .shaders
            .get_mut(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.invalidate_uniform_values();

        result
    }
}
