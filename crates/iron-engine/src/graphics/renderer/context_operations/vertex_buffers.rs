use crate::{
    error::EngineResult,
    graphics::buffers::{BufferUsage, VertexBufferId},
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_vertex_buffer(
        &mut self,
        data: &[f32],
        usage: BufferUsage,
    ) -> EngineResult<VertexBufferId> {
        self.ensure_current();
        self.renderer.create_vertex_buffer(data, usage)
    }

    pub fn delete_vertex_buffer(&mut self, id: VertexBufferId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_vertex_buffer(id)
    }
}
