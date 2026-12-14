use crate::{
    error::EngineResult,
    graphics::{
        geometry::{MeshId, VertexArrayId},
        materials::MaterialId,
        shaders::ShaderId,
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn draw_triangles(&mut self, array: VertexArrayId, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_triangles(array, shader)
    }

    pub fn draw_mesh(&mut self, mesh: MeshId, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_mesh(mesh, shader)
    }

    pub fn draw_triangles_with_material(
        &mut self,
        array: VertexArrayId,
        material: MaterialId,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_triangles_with_material(array, material)
    }

    pub fn draw_mesh_with_material(
        &mut self,
        mesh: MeshId,
        material: MaterialId,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_mesh_with_material(mesh, material)
    }
}
