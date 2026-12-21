use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        buffers::{BufferUsage, IndexBuffer},
        geometry::{Mesh, MeshId, VertexLayout},
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_mesh(
        &mut self,
        vertices: &[f32],
        indices: &[u32],
        layout: &VertexLayout,
        usage: BufferUsage,
    ) -> EngineResult<MeshId> {
        Mesh::validate(vertices, indices, layout)?;

        self.check_budget(
            (std::mem::size_of_val(vertices) as u64)
                .saturating_add(std::mem::size_of_val(indices) as u64),
        )?;
        let vertex_buffer = self.create_vertex_buffer(vertices, usage)?;
        let vertex_array = match self.create_vertex_array(vertex_buffer, layout) {
            Ok(array) => array,

            Err(error) => {
                let _ = self.delete_vertex_buffer(vertex_buffer);

                return Err(error);
            }
        };

        let transfer = self.profiler.transfer_start();
        let index_buffer = match IndexBuffer::new(&self.gl, indices, usage) {
            Ok(buffer) => buffer,

            Err(error) => {
                let _ = self.delete_vertex_array(vertex_array);
                let _ = self.delete_vertex_buffer(vertex_buffer);

                return Err(error);
            }
        };

        self.profiler.record_transfer(transfer);
        self.profiler.record_resource_creation();
        self.profiler
            .record_buffer_upload(std::mem::size_of_val(indices) as u64);

        let array = self
            .vertex_arrays
            .get(vertex_array)
            .expect("Newly created VAO is missing");

        array.bind(&self.gl);
        index_buffer.bind(&self.gl);

        let error = unsafe {
            let error = self.gl.get_error();

            self.gl.bind_vertex_array(None);

            error
        };

        if error != glow::NO_ERROR {
            let _ = self.delete_vertex_array(vertex_array);

            index_buffer.destroy(&self.gl);
            self.profiler.record_resource_destruction();

            let _ = self.delete_vertex_buffer(vertex_buffer);

            return Err(EngineError::OpenGlError(error));
        }

        let mesh = Mesh::new(vertex_buffer, vertex_array, index_buffer);

        Ok(self.meshes.insert(mesh))
    }

    pub(crate) fn delete_mesh(&mut self, id: MeshId) -> EngineResult<()> {
        let mesh = self
            .meshes
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;
        let (vertex_buffer, vertex_array, index_buffer) = mesh.into_parts();

        self.delete_vertex_array(vertex_array)?;
        index_buffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();
        self.delete_vertex_buffer(vertex_buffer)?;

        Ok(())
    }
}
