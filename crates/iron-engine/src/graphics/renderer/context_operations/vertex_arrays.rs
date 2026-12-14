use crate::{
    error::EngineResult,

    graphics::{
        buffers::VertexBufferId,

        geometry::{
            VertexArrayId,
            VertexLayout,
        },
    },
};

use super::super::RenderContext;


impl RenderContext<'_> {
    pub fn create_vertex_array(&mut self, buffer: VertexBufferId, layout: &VertexLayout) -> EngineResult<VertexArrayId> {
        self.ensure_current();
        self.renderer.create_vertex_array(buffer, layout)
    }


    pub fn delete_vertex_array(&mut self, id: VertexArrayId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_vertex_array(id)
    }
}
