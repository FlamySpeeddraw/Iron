use super::super::RenderContext;
use crate::{
    BufferUsage, ComputeShaderId, DispatchIndirectCommand, DrawIndexedIndirectCommand,
    DrawIndirectCommand, EngineResult, IndirectBuffer, IndirectCapabilities, IndirectCommand,
    MeshId, ShaderId, VertexArrayId,
};

impl RenderContext<'_> {
    pub fn indirect_capabilities(&self) -> IndirectCapabilities {
        self.renderer.indirect_capabilities()
    }
    pub fn create_draw_indirect_buffer(
        &mut self,
        array: VertexArrayId,
        commands: &[DrawIndirectCommand],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<DrawIndirectCommand>> {
        self.ensure_current();
        self.renderer
            .create_draw_indirect_buffer(array, commands, usage)
    }
    pub fn create_indexed_indirect_buffer(
        &mut self,
        mesh: MeshId,
        commands: &[DrawIndexedIndirectCommand],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<DrawIndexedIndirectCommand>> {
        self.ensure_current();
        self.renderer
            .create_indexed_indirect_buffer(mesh, commands, usage)
    }
    pub fn create_dispatch_indirect_buffer(
        &mut self,
        commands: &[DispatchIndirectCommand],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<DispatchIndirectCommand>> {
        self.ensure_current();
        self.renderer
            .create_dispatch_indirect_buffer(commands, usage)
    }
    pub fn update_indirect_buffer<C: IndirectCommand>(
        &mut self,
        buffer: IndirectBuffer<C>,
        first: usize,
        commands: &[C],
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer
            .update_indirect_buffer(buffer, first, commands)
    }
    pub fn draw_indirect(
        &mut self,
        shader: ShaderId,
        buffer: IndirectBuffer<DrawIndirectCommand>,
        first: usize,
        count: usize,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_indirect(shader, buffer, first, count)
    }
    pub fn draw_indexed_indirect(
        &mut self,
        shader: ShaderId,
        buffer: IndirectBuffer<DrawIndexedIndirectCommand>,
        first: usize,
        count: usize,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer
            .draw_indexed_indirect(shader, buffer, first, count)
    }
    pub fn dispatch_compute_indirect(
        &mut self,
        shader: ComputeShaderId,
        buffer: IndirectBuffer<DispatchIndirectCommand>,
        index: usize,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer
            .dispatch_compute_indirect(shader, buffer, index)
    }
    pub fn bind_indirect_buffer<C: IndirectCommand>(
        &mut self,
        buffer: IndirectBuffer<C>,
        binding: u32,
    ) -> EngineResult<()> {
        self.bind_shader_storage_buffer(buffer.storage, binding)
    }
    pub fn delete_indirect_buffer<C: IndirectCommand>(
        &mut self,
        buffer: IndirectBuffer<C>,
    ) -> EngineResult<()> {
        self.delete_shader_storage_buffer(buffer.storage)
    }
}
