use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        buffers::{BufferUsage, UniformBuffer, UniformBufferId},
        shaders::ShaderId,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn max_uniform_block_size(&self) -> usize {
        self.capabilities.max_uniform_block_size
    }

    pub(crate) fn max_uniform_buffer_bindings(&self) -> u32 {
        self.capabilities.max_uniform_buffer_bindings
    }

    pub(in super::super) fn validate_uniform_binding(&self, binding: u32) -> EngineResult<()> {
        if binding >= self.capabilities.max_uniform_buffer_bindings {
            return Err(EngineError::InvalidUniformBindingPoint {
                binding,
                maximum: self.capabilities.max_uniform_buffer_bindings,
            });
        }

        Ok(())
    }

    pub(crate) fn create_uniform_buffer(
        &mut self,
        size: usize,
        usage: BufferUsage,
    ) -> EngineResult<UniformBufferId> {
        let maximum = self
            .capabilities
            .max_uniform_block_size
            .min(i32::MAX as usize);

        if size == 0 || size > maximum {
            return Err(EngineError::InvalidUniformBufferSize { size, maximum });
        }

        self.check_gl_error()?;

        self.check_budget(size as u64)?;

        let buffer = UniformBuffer::new(&self.gl, size, usage)?;

        self.profiler.record_resource_creation();
        Ok(self.uniform_buffers.insert(buffer))
    }

    pub(crate) fn update_uniform_buffer(
        &mut self,
        id: UniformBufferId,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        let buffer = self
            .uniform_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        self.check_gl_error()?;

        let transfer = self.profiler.transfer_start();
        buffer.update(&self.gl, offset, data)?;
        self.profiler.record_transfer(transfer);
        self.profiler.record_buffer_upload(data.len() as u64);

        Ok(())
    }

    pub(crate) fn bind_uniform_buffer(
        &mut self,
        id: UniformBufferId,
        binding: u32,
    ) -> EngineResult<()> {
        self.validate_uniform_binding(binding)?;

        let buffer = self
            .uniform_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if self.uniform_buffer_bindings.get(&binding) == Some(&(id, None)) {
            return Ok(());
        }

        self.check_gl_error()?;

        buffer.bind(&self.gl, binding);

        self.check_gl_error()?;
        self.uniform_buffer_bindings.insert(binding, (id, None));

        Ok(())
    }

    pub(crate) fn unbind_uniform_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.validate_uniform_binding(binding)?;

        if !self.uniform_buffer_bindings.contains_key(&binding) {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl
                .bind_buffer_base(glow::UNIFORM_BUFFER, binding, None);
        }

        self.check_gl_error()?;
        self.uniform_buffer_bindings.remove(&binding);

        Ok(())
    }

    pub(crate) fn delete_uniform_buffer(&mut self, id: UniformBufferId) -> EngineResult<()> {
        if self.uniform_buffers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let bindings: Vec<u32> = self
            .uniform_buffer_bindings
            .iter()
            .filter_map(
                |(&binding, &(buffer, _))| {
                    if buffer == id { Some(binding) } else { None }
                },
            )
            .collect();

        for binding in bindings {
            self.unbind_uniform_buffer(binding)?;
        }

        let buffer = self
            .uniform_buffers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        Ok(())
    }

    pub(crate) fn bind_uniform_block(
        &mut self,
        shader_id: ShaderId,
        name: &str,
        binding: u32,
    ) -> EngineResult<()> {
        self.validate_uniform_binding(binding)?;

        self.check_gl_error()?;

        let shader = self
            .shaders
            .get_mut(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.bind_uniform_block(&self.gl, name, binding)
    }

    pub(in super::super) fn validate_uniform_blocks(
        &self,
        shader_id: ShaderId,
    ) -> EngineResult<()> {
        let shader = self
            .shaders
            .get(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        for block in shader.uniform_blocks() {
            let binding = shader.uniform_block_binding(block.index);
            let &(buffer_id, allocation) = self
                .uniform_buffer_bindings
                .get(&binding)
                .ok_or(EngineError::UniformBindingNotFound { binding })?;
            let available = match allocation {
                Some(id) => self.gpu_allocation_info(id)?.size,
                None => self
                    .uniform_buffers
                    .get(buffer_id)
                    .ok_or(EngineError::InvalidGraphicsResource)?
                    .size(),
            };
            if available < block.size {
                return Err(EngineError::UniformBufferTooSmall {
                    required: block.size,
                    available,
                });
            }
        }

        Ok(())
    }
}
