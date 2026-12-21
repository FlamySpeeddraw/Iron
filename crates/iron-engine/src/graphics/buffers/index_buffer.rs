use glow::HasContext;

use crate::error::{EngineError, EngineResult};

use super::BufferUsage;

pub(crate) struct IndexBuffer {
    buffer: glow::NativeBuffer,
    index_count: i32,
}

impl IndexBuffer {
    pub(crate) fn new(
        gl: &glow::Context,
        indices: &[u32],
        usage: BufferUsage,
    ) -> EngineResult<Self> {
        let size = std::mem::size_of_val(indices);

        if indices.is_empty() || size > i32::MAX as usize {
            return Err(EngineError::InvalidIndexBuffer);
        }

        unsafe {
            let buffer = gl.create_buffer().map_err(EngineError::BufferCreation)?;
            let bytes = std::slice::from_raw_parts(indices.as_ptr() as *const u8, size);

            gl.bind_buffer(glow::COPY_WRITE_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::COPY_WRITE_BUFFER, bytes, usage.to_gl());

            let error = gl.get_error();

            gl.bind_buffer(glow::COPY_WRITE_BUFFER, None);

            if error != glow::NO_ERROR {
                gl.delete_buffer(buffer);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self {
                buffer,
                index_count: indices.len() as i32,
            })
        }
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.buffer));
        }
    }

    pub(crate) fn validate_base_vertex(
        &self,
        gl: &glow::Context,
        first: u32,
        count: u32,
        base: i32,
        vertices: u32,
    ) -> EngineResult<()> {
        if first > self.index_count as u32 || count > self.index_count as u32 - first {
            return Err(EngineError::InvalidIndexBuffer);
        }
        let mut block = [0u8; 4096];
        let mut offset = first as usize * 4;
        let mut remaining = count as usize * 4;
        while remaining > 0 {
            let size = remaining.min(block.len());
            super::readback::read(gl, self.buffer, offset, &mut block[..size])?;
            for &word in block[..size].as_chunks::<4>().0 {
                let index = u32::from_ne_bytes(word);
                if index
                    .checked_add_signed(base)
                    .is_none_or(|value| value >= vertices)
                {
                    return Err(EngineError::InvalidIndexBuffer);
                }
            }
            offset += size;
            remaining -= size;
        }
        Ok(())
    }
    pub(crate) fn index_count(&self) -> i32 {
        self.index_count
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_buffer(self.buffer);
        }
    }
}
