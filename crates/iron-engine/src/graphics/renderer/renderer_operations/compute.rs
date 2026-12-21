use glow::HasContext;

use crate::{ComputeLimits, ComputeShaderId, EngineError, EngineResult, WorkgroupCount};

use crate::graphics::compute::ComputeShader;

use super::super::Renderer;

impl Renderer {
    pub(crate) fn compute_limits(&self) -> ComputeLimits {
        self.compute_limits
    }

    pub(crate) fn create_compute_shader(&mut self, source: &str) -> EngineResult<ComputeShaderId> {
        self.check_gl_error()?;

        let shader = ComputeShader::new(&self.gl, &mut self.shader_cache, source)?;

        if let Err(error) = self.check_gl_error() {
            shader.destroy(&self.gl);

            return Err(error);
        }

        self.profiler.record_resource_creation();
        Ok(self.compute_shaders.insert(shader))
    }

    pub(crate) fn delete_compute_shader(&mut self, id: ComputeShaderId) -> EngineResult<()> {
        self.check_gl_error()?;

        let shader = self
            .compute_shaders
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        self.check_gl_error()
    }

    pub(crate) fn dispatch_compute(
        &mut self,
        id: ComputeShaderId,
        groups: WorkgroupCount,
    ) -> EngineResult<()> {
        if !self.compute_limits.supports_dispatch(groups) {
            return Err(EngineError::InvalidWorkgroupCount);
        }

        let program = self
            .compute_shaders
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .handle();

        self.check_gl_error()?;

        let previous = unsafe { self.gl.get_parameter_program(glow::CURRENT_PROGRAM) };

        unsafe {
            self.gl.use_program(Some(program));
        }

        let result = self.check_gl_error().and_then(|_| {
            unsafe {
                self.gl.dispatch_compute(groups.x, groups.y, groups.z);
            }

            self.check_gl_error()
        });

        unsafe {
            self.gl.use_program(previous);
        }

        let result = result.and(self.check_gl_error());

        if result.is_ok() {
            if previous != Some(program) {
                self.profiler.record_shader_change();
                self.profiler.record_shader_change();
            }
            self.profiler
                .record_compute_dispatch(groups.x, groups.y, groups.z);
        }

        result
    }

    fn compute_uniform(
        &mut self,
        id: ComputeShaderId,
        name: &str,
    ) -> EngineResult<(glow::NativeProgram, glow::NativeUniformLocation)> {
        let shader = self
            .compute_shaders
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let location = shader.uniform_location(&self.gl, name)?;

        Ok((shader.handle(), location))
    }

    pub(crate) fn set_compute_uniform_float(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: f32,
    ) -> EngineResult<()> {
        self.check_gl_error()?;

        let (program, location) = self.compute_uniform(id, name)?;

        unsafe {
            self.gl
                .program_uniform_1_f32(program, Some(&location), value);
        }

        self.check_gl_error()
    }

    pub(crate) fn set_compute_uniform_int(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: i32,
    ) -> EngineResult<()> {
        self.check_gl_error()?;

        let (program, location) = self.compute_uniform(id, name)?;

        unsafe {
            self.gl
                .program_uniform_1_i32(program, Some(&location), value);
        }

        self.check_gl_error()
    }

    pub(crate) fn set_compute_uniform_uint(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: u32,
    ) -> EngineResult<()> {
        self.check_gl_error()?;

        let (program, location) = self.compute_uniform(id, name)?;

        unsafe {
            self.gl
                .program_uniform_1_u32(program, Some(&location), value);
        }

        self.check_gl_error()
    }

    pub(crate) fn set_compute_uniform_vec3(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: [f32; 3],
    ) -> EngineResult<()> {
        self.check_gl_error()?;

        let (program, location) = self.compute_uniform(id, name)?;

        unsafe {
            self.gl
                .program_uniform_3_f32(program, Some(&location), value[0], value[1], value[2]);
        }

        self.check_gl_error()
    }

    pub(crate) fn compute_memory_barrier(&mut self) -> EngineResult<()> {
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::SHADER_STORAGE_BARRIER_BIT);
        }

        self.check_gl_error()
    }
}
