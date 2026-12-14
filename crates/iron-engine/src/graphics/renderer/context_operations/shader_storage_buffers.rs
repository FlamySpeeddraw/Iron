use crate::{
    error::EngineResult,
    graphics::buffers::{BufferUsage, ShaderStorageBufferId},
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_shader_storage_buffer(
        &mut self,
        size: usize,
        usage: BufferUsage,
    ) -> EngineResult<ShaderStorageBufferId> {
        self.ensure_current();
        self.renderer.create_shader_storage_buffer(size, usage)
    }

    pub fn update_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.update_shader_storage_buffer(id, offset, data)
    }

    pub fn update_shader_storage_buffer_f32(
        &mut self,
        id: ShaderStorageBufferId,
        offset: usize,
        data: &[f32],
    ) -> EngineResult<()> {
        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const u8, std::mem::size_of_val(data))
        };

        self.update_shader_storage_buffer(id, offset, bytes)
    }

    pub fn read_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
        offset: usize,
        data: &mut [u8],
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.read_shader_storage_buffer(id, offset, data)
    }

    pub fn read_shader_storage_buffer_f32(
        &mut self,
        id: ShaderStorageBufferId,
        offset: usize,
        data: &mut [f32],
    ) -> EngineResult<()> {
        let size = std::mem::size_of_val(data);
        let bytes = unsafe { std::slice::from_raw_parts_mut(data.as_mut_ptr() as *mut u8, size) };

        self.read_shader_storage_buffer(id, offset, bytes)
    }

    pub fn bind_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
        binding: u32,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_shader_storage_buffer(id, binding)
    }

    pub fn unbind_shader_storage_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.unbind_shader_storage_buffer(binding)
    }

    pub fn delete_shader_storage_buffer(&mut self, id: ShaderStorageBufferId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_shader_storage_buffer(id)
    }

    pub fn shader_storage_barrier(&mut self) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.shader_storage_barrier()
    }

    pub fn buffer_update_barrier(&mut self) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.buffer_update_barrier()
    }

    pub fn all_memory_barriers(&mut self) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.all_memory_barriers()
    }
}
