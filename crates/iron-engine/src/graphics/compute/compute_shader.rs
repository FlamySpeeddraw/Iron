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
    pub(crate) fn new(gl: &glow::Context, source: &str) -> EngineResult<Self> {
        unsafe {
            let shader = gl
                .create_shader(glow::COMPUTE_SHADER)
                .map_err(EngineError::ComputeShaderCreation)?;

            gl.shader_source(shader, source);
            gl.compile_shader(shader);

            if !gl.get_shader_compile_status(shader) {
                let message = gl.get_shader_info_log(shader);

                gl.delete_shader(shader);

                return Err(EngineError::ComputeShaderCompilation(message));
            }

            let program = match gl.create_program() {
                Ok(program) => program,
                Err(message) => {
                    gl.delete_shader(shader);

                    return Err(EngineError::ComputeShaderCreation(message));
                }
            };

            gl.attach_shader(program, shader);
            gl.link_program(program);

            let linked = gl.get_program_link_status(program);

            gl.detach_shader(program, shader);
            gl.delete_shader(shader);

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
