use crate::{
    error::EngineResult,
    graphics::{
        buffers::BufferUsage,
        geometry::{MeshId, VertexLayout},
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_mesh(
        &mut self,
        vertices: &[f32],
        indices: &[u32],
        layout: &VertexLayout,
    ) -> EngineResult<MeshId> {
        self.create_mesh_with_usage(vertices, indices, layout, BufferUsage::Static)
    }

    pub fn create_mesh_with_usage(
        &mut self,
        vertices: &[f32],
        indices: &[u32],
        layout: &VertexLayout,
        usage: BufferUsage,
    ) -> EngineResult<MeshId> {
        self.ensure_current();
        self.renderer.create_mesh(vertices, indices, layout, usage)
    }

    pub fn delete_mesh(&mut self, id: MeshId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_mesh(id)
    }
}
