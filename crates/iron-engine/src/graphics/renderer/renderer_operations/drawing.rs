use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        geometry::{MeshId, VertexArrayId},
        materials::MaterialId,
        shaders::ShaderId,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn draw_triangles(
        &mut self,
        array_id: VertexArrayId,
        shader_id: ShaderId,
    ) -> EngineResult<()> {
        self.validate_uniform_blocks(shader_id)?;

        self.bind_draw_pipeline(shader_id)?;

        let array = self
            .vertex_arrays
            .get(array_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let vertex_count = array.vertex_count();

        array.bind(&self.gl);

        unsafe {
            self.gl.draw_arrays(glow::TRIANGLES, 0, vertex_count);

            self.gl.bind_vertex_array(None);
        }

        self.profiler.record_draw(vertex_count.max(0) as u64);

        Ok(())
    }

    pub(crate) fn draw_mesh(&mut self, mesh_id: MeshId, shader_id: ShaderId) -> EngineResult<()> {
        self.validate_uniform_blocks(shader_id)?;
        self.bind_draw_pipeline(shader_id)?;

        self.draw_bound_mesh(mesh_id)
    }

    pub(crate) fn draw_mesh_with_pipeline(
        &mut self,
        mesh_id: MeshId,
        pipeline: crate::PipelineId,
    ) -> EngineResult<()> {
        let descriptor = self.pipeline_descriptor(pipeline)?;
        self.validate_uniform_blocks(descriptor.shader)?;
        self.bind_pipeline(pipeline)?;
        self.draw_bound_mesh(mesh_id)
    }

    fn draw_bound_mesh(&mut self, mesh_id: MeshId) -> EngineResult<()> {
        let mesh = self
            .meshes
            .get(mesh_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let array = self
            .vertex_arrays
            .get(mesh.vertex_array())
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let index_count = mesh.index_count();

        array.bind(&self.gl);

        unsafe {
            self.gl
                .draw_elements(glow::TRIANGLES, index_count, glow::UNSIGNED_INT, 0);

            self.gl.bind_vertex_array(None);
        }

        self.profiler.record_indexed_draw(index_count.max(0) as u64);

        Ok(())
    }

    pub(crate) fn draw_mesh_with_material(
        &mut self,
        mesh: MeshId,
        material: MaterialId,
    ) -> EngineResult<()> {
        if self.meshes.get(mesh).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let shader = self.apply_material(material)?;

        self.draw_mesh(mesh, shader)
    }

    pub(crate) fn draw_triangles_with_material(
        &mut self,
        array: VertexArrayId,
        material: MaterialId,
    ) -> EngineResult<()> {
        if self.vertex_arrays.get(array).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let shader = self.apply_material(material)?;

        self.draw_triangles(array, shader)
    }
}
