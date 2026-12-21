use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        buffers::VertexBufferId,
        geometry::{VertexArray, VertexArrayId, VertexLayout},
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_vertex_array(
        &mut self,
        buffer_id: VertexBufferId,
        layout: &VertexLayout,
    ) -> EngineResult<VertexArrayId> {
        let buffer = self
            .vertex_buffers
            .get(buffer_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let array = VertexArray::new(&self.gl, buffer_id, buffer, layout)?;

        self.profiler.record_resource_creation();
        Ok(self.vertex_arrays.insert(array))
    }

    pub(crate) fn delete_vertex_array(&mut self, id: VertexArrayId) -> EngineResult<()> {
        let array = self
            .vertex_arrays
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        array.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        Ok(())
    }
}
