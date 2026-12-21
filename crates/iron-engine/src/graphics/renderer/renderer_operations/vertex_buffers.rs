use crate::{
    BufferUsage, VertexBufferId,
    error::{EngineError, EngineResult},
    graphics::buffers::VertexBuffer,
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_vertex_buffer(
        &mut self,
        data: &[f32],
        usage: BufferUsage,
    ) -> EngineResult<VertexBufferId> {
        self.check_budget(std::mem::size_of_val(data) as u64)?;
        let transfer = self.profiler.transfer_start();
        let buffer = VertexBuffer::new(&self.gl, data, usage)?;

        self.profiler.record_transfer(transfer);
        self.profiler
            .record_buffer_upload(std::mem::size_of_val(data) as u64);
        self.profiler.record_resource_creation();
        Ok(self.vertex_buffers.insert(buffer))
    }

    pub(crate) fn delete_vertex_buffer(&mut self, id: VertexBufferId) -> EngineResult<()> {
        if self
            .vertex_arrays
            .values()
            .any(|array| array.vertex_buffer() == id)
        {
            return Err(EngineError::ResourceInUse);
        }

        let buffer = self
            .vertex_buffers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        Ok(())
    }
}
