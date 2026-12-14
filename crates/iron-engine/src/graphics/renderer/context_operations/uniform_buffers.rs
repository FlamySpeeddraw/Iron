use crate::{
    error::EngineResult,
    graphics::{
        buffers::{BufferUsage, UniformBufferId},
        shaders::ShaderId,
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn max_uniform_block_size(&self) -> usize {
        self.renderer.max_uniform_block_size()
    }

    pub fn max_uniform_buffer_bindings(&self) -> u32 {
        self.renderer.max_uniform_buffer_bindings()
    }

    pub fn create_uniform_buffer(
        &mut self,
        size: usize,
        usage: BufferUsage,
    ) -> EngineResult<UniformBufferId> {
        self.ensure_current();
        self.renderer.create_uniform_buffer(size, usage)
    }

    pub fn update_uniform_buffer(
        &mut self,
        id: UniformBufferId,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.update_uniform_buffer(id, offset, data)
    }

    pub fn update_uniform_buffer_f32(
        &mut self,
        id: UniformBufferId,
        offset: usize,
        data: &[f32],
    ) -> EngineResult<()> {
        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const u8, std::mem::size_of_val(data))
        };

        self.update_uniform_buffer(id, offset, bytes)
    }

    pub fn bind_uniform_buffer(&mut self, id: UniformBufferId, binding: u32) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_uniform_buffer(id, binding)
    }

    pub fn unbind_uniform_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.unbind_uniform_buffer(binding)
    }

    pub fn bind_uniform_block(
        &mut self,
        shader: ShaderId,
        name: &str,
        binding: u32,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_uniform_block(shader, name, binding)
    }

    pub fn delete_uniform_buffer(&mut self, id: UniformBufferId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_uniform_buffer(id)
    }
}
