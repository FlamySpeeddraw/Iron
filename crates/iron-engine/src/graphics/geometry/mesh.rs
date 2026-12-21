use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        buffers::{IndexBuffer, VertexBufferId},
        resources::ResourceId,
    },
};

use super::{VertexArrayId, VertexLayout};

pub enum MeshResource {}

pub type MeshId = ResourceId<MeshResource>;

pub(crate) struct Mesh {
    vertex_buffer: VertexBufferId,
    vertex_array: VertexArrayId,
    index_buffer: IndexBuffer,
}

impl Mesh {
    pub(crate) fn new(
        vertex_buffer: VertexBufferId,
        vertex_array: VertexArrayId,
        index_buffer: IndexBuffer,
    ) -> Self {
        Self {
            vertex_buffer,
            vertex_array,
            index_buffer,
        }
    }

    pub(crate) fn vertex_array(&self) -> VertexArrayId {
        self.vertex_array
    }

    pub(crate) fn index_buffer(&self) -> &IndexBuffer {
        &self.index_buffer
    }
    pub(crate) fn index_count(&self) -> i32 {
        self.index_buffer.index_count()
    }

    pub(crate) fn into_parts(self) -> (VertexBufferId, VertexArrayId, IndexBuffer) {
        (self.vertex_buffer, self.vertex_array, self.index_buffer)
    }

    pub(crate) fn validate(
        vertices: &[f32],
        indices: &[u32],
        layout: &VertexLayout,
    ) -> EngineResult<()> {
        if !layout.is_valid() {
            return Err(EngineError::InvalidVertexLayout);
        }

        let size = std::mem::size_of_val(vertices);
        let stride = layout.stride as usize;

        if size == 0 || size > i32::MAX as usize || !size.is_multiple_of(stride) {
            return Err(EngineError::InvalidVertexBuffer);
        }

        if indices.is_empty() || std::mem::size_of_val(indices) > i32::MAX as usize {
            return Err(EngineError::InvalidIndexBuffer);
        }

        if !indices.len().is_multiple_of(3) {
            return Err(EngineError::InvalidIndexCount);
        }

        let vertex_count = size / stride;

        for &index in indices {
            if index as usize >= vertex_count {
                return Err(EngineError::IndexOutOfBounds {
                    index,
                    vertex_count,
                });
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::graphics::VertexAttribute;

    const VERTICES: [f32; 12] = [
        -0.5, 0.5, 0.0, 0.5, 0.5, 0.0, 0.5, -0.5, 0.0, -0.5, -0.5, 0.0,
    ];

    fn layout() -> VertexLayout {
        VertexLayout::new(
            12,
            vec![VertexAttribute {
                location: 0,
                components: 3,
                offset: 0,
            }],
        )
    }

    #[test]
    fn valid_quad() {
        let indices = [0, 2, 1, 0, 3, 2];

        assert!(Mesh::validate(&VERTICES, &indices, &layout()).is_ok());
    }

    #[test]
    fn empty_vertices() {
        assert!(matches!(
            Mesh::validate(&[], &[0, 1, 2], &layout()),
            Err(EngineError::InvalidVertexBuffer)
        ));
    }

    #[test]
    fn empty_indices() {
        assert!(matches!(
            Mesh::validate(&VERTICES, &[], &layout()),
            Err(EngineError::InvalidIndexBuffer)
        ));
    }

    #[test]
    fn invalid_index_count() {
        assert!(matches!(
            Mesh::validate(&VERTICES, &[0, 1, 2, 3], &layout()),
            Err(EngineError::InvalidIndexCount)
        ));
    }

    #[test]
    fn index_out_of_bounds() {
        assert!(matches!(
            Mesh::validate(&VERTICES, &[0, 1, 8], &layout()),
            Err(EngineError::IndexOutOfBounds {
                index: 8,
                vertex_count: 4
            })
        ));
    }

    #[test]
    fn invalid_vertex_data_size() {
        assert!(matches!(
            Mesh::validate(&[0.0, 1.0], &[0, 1, 2], &layout()),
            Err(EngineError::InvalidVertexBuffer)
        ));
    }

    #[test]
    fn invalid_layout() {
        let layout = VertexLayout::new(0, vec![]);

        assert!(matches!(
            Mesh::validate(&VERTICES, &[0, 1, 2], &layout),
            Err(EngineError::InvalidVertexLayout)
        ));
    }
}
