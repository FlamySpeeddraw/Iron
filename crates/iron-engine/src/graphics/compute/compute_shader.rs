use std::collections::HashMap;

use glow::HasContext;

use crate::graphics::resources::ResourceId;
use crate::{EngineError, EngineResult};

pub enum ComputeShaderResource {}

pub type ComputeShaderId = ResourceId<ComputeShaderResource>;

pub(crate) struct ComputeShader {
    program: glow::NativeProgram,
    uniforms: HashMap<String, glow::NativeUniformLocation>,
}

impl ComputeShader {
    pub(crate) fn new(
        gl: &glow::Context,
        cache: &mut crate::graphics::shaders::ShaderCache,
        source: &str,
    ) -> EngineResult<Self> {
        let shader = cache.compile(gl, crate::graphics::shaders::ShaderStage::Compute, source)?;
        unsafe {
            let program = gl
                .create_program()
                .map_err(EngineError::ComputeShaderCreation)?;
            gl.attach_shader(program, shader);
            gl.link_program(program);

            let linked = gl.get_program_link_status(program);

            gl.detach_shader(program, shader);

            if !linked {
                let message = gl.get_program_info_log(program);

                gl.delete_program(program);

                return Err(EngineError::ComputeShaderLinking(message));
            }

            Ok(Self {
                program,
                uniforms: HashMap::new(),
            })
        }
    }

    pub(crate) fn handle(&self) -> glow::NativeProgram {
        self.program
    }

    pub(crate) fn uniform_location(
        &mut self,
        gl: &glow::Context,
        name: &str,
    ) -> EngineResult<glow::NativeUniformLocation> {
        if let Some(location) = self.uniforms.get(name) {
            return Ok(*location);
        }

        let location = unsafe { gl.get_uniform_location(self.program, name) }
            .ok_or_else(|| EngineError::InvalidComputeUniform(name.to_owned()))?;

        self.uniforms.insert(name.to_owned(), location);

        Ok(location)
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
        }
    }
}
