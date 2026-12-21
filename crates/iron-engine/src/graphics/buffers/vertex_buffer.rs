use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::resources::ResourceId,
};

pub enum VertexBufferResource {}

pub type VertexBufferId = ResourceId<VertexBufferResource>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferUsage {
    Static,
    Dynamic,
    Stream,
}

impl BufferUsage {
    pub(crate) fn to_gl(self) -> u32 {
        match self {
            Self::Static => glow::STATIC_DRAW,
            Self::Dynamic => glow::DYNAMIC_DRAW,
            Self::Stream => glow::STREAM_DRAW,
        }
    }
}

pub(crate) struct VertexBuffer {
    buffer: glow::NativeBuffer,
    size: usize,
}

impl VertexBuffer {
    pub(crate) fn new(gl: &glow::Context, data: &[f32], usage: BufferUsage) -> EngineResult<Self> {
        let size = std::mem::size_of_val(data);

        if size == 0 || size > i32::MAX as usize {
            return Err(EngineError::InvalidVertexBuffer);
        }

        unsafe {
            let buffer = gl.create_buffer().map_err(EngineError::BufferCreation)?;
            let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, size);

            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, usage.to_gl());

            let error = gl.get_error();

            gl.bind_buffer(glow::ARRAY_BUFFER, None);

            if error != glow::NO_ERROR {
                gl.delete_buffer(buffer);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self { buffer, size })
        }
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
        }
    }

    pub(crate) fn size(&self) -> usize {
        self.size
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_buffer(self.buffer);
        }
    }

    pub(crate) fn from_native(buffer: glow::NativeBuffer, size: usize) -> Self {
        Self { buffer, size }
    }
}
