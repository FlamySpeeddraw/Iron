use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::buffers::{BufferUsage, ShaderStorageBuffer, ShaderStorageBufferId},
};

use super::super::Renderer;

impl Renderer {
    fn require_ssbo(&self) -> EngineResult<()> {
        if !self.capabilities.supports_ssbo {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "Shader Storage Buffer Objects",
            });
        }

        Ok(())
    }

    fn validate_shader_storage_binding(&self, binding: u32) -> EngineResult<()> {
        self.require_ssbo()?;

        let maximum = self.capabilities.max_shader_storage_buffer_bindings;

        if binding >= maximum {
            return Err(EngineError::InvalidShaderStorageBindingPoint { binding, maximum });
        }

        Ok(())
    }

    pub(crate) fn create_shader_storage_buffer(
        &mut self,
        size: usize,
        usage: BufferUsage,
    ) -> EngineResult<ShaderStorageBufferId> {
        self.require_ssbo()?;

        let maximum = self
            .capabilities
            .max_shader_storage_block_size
            .min(i32::MAX as usize);

        if size == 0 || size > maximum {
            return Err(EngineError::InvalidShaderStorageBufferSize { size, maximum });
        }

        self.check_gl_error()?;

        let buffer = ShaderStorageBuffer::new(&self.gl, size, usage)?;

        self.profiler.record_resource_creation();
        Ok(self.shader_storage_buffers.insert(buffer))
    }

    pub(crate) fn update_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        self.require_ssbo()?;

        let buffer = self
            .shader_storage_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        self.check_gl_error()?;

        let transfer = self.profiler.transfer_start();
        buffer.update(&self.gl, offset, data)?;
        self.profiler.record_transfer(transfer);
        self.profiler.record_buffer_upload(data.len() as u64);

        Ok(())
    }

    pub(crate) fn read_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
        offset: usize,
        data: &mut [u8],
    ) -> EngineResult<()> {
        self.require_ssbo()?;

        let buffer = self
            .shader_storage_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        self.check_gl_error()?;

        let start = self.profiler.transfer_start();
        buffer.read(&self.gl, offset, data)?;
        if let Some(start) = start
            && let Some(metrics) = self.profiler.resource_metrics()
        {
            metrics.readback_time = metrics.readback_time.saturating_add(start.elapsed());
            metrics.readback_bytes = metrics.readback_bytes.saturating_add(data.len() as u64);
        }
        Ok(())
    }

    pub(crate) fn bind_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
        binding: u32,
    ) -> EngineResult<()> {
        self.validate_shader_storage_binding(binding)?;

        let buffer = self
            .shader_storage_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if self.shader_storage_buffer_bindings.get(&binding) == Some(&id) {
            return Ok(());
        }

        self.check_gl_error()?;

        buffer.bind(&self.gl, binding);

        self.check_gl_error()?;
        self.shader_storage_buffer_bindings.insert(binding, id);

        Ok(())
    }

    pub(crate) fn unbind_shader_storage_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.validate_shader_storage_binding(binding)?;

        if !self.shader_storage_buffer_bindings.contains_key(&binding) {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl
                .bind_buffer_base(glow::SHADER_STORAGE_BUFFER, binding, None);
        }

        self.check_gl_error()?;
        self.shader_storage_buffer_bindings.remove(&binding);

        Ok(())
    }

    pub(crate) fn delete_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
    ) -> EngineResult<()> {
        self.require_ssbo()?;

        if self.shader_storage_buffers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let bindings: Vec<u32> = self
            .shader_storage_buffer_bindings
            .iter()
            .filter_map(
                |(&binding, &buffer)| {
                    if buffer == id { Some(binding) } else { None }
                },
            )
            .collect();

        for binding in bindings {
            self.unbind_shader_storage_buffer(binding)?;
        }

        let buffer = self
            .shader_storage_buffers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        Ok(())
    }

    pub(crate) fn shader_storage_barrier(&self) -> EngineResult<()> {
        self.require_ssbo()?;
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::SHADER_STORAGE_BARRIER_BIT);
        }

        self.check_gl_error()
    }

    pub(crate) fn buffer_update_barrier(&self) -> EngineResult<()> {
        self.require_ssbo()?;
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::BUFFER_UPDATE_BARRIER_BIT);
        }

        self.check_gl_error()
    }

    pub(crate) fn all_memory_barriers(&self) -> EngineResult<()> {
        self.require_ssbo()?;
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::ALL_BARRIER_BITS);
        }

        self.check_gl_error()
    }
}
