use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::resources::ResourceId,
};

use super::BufferUsage;

pub enum ShaderStorageBufferResource {}

pub type ShaderStorageBufferId = ResourceId<ShaderStorageBufferResource>;

pub(crate) struct ShaderStorageBuffer {
    buffer: glow::NativeBuffer,
    size: usize,
}

impl ShaderStorageBuffer {
    pub(crate) fn new(gl: &glow::Context, size: usize, usage: BufferUsage) -> EngineResult<Self> {
        Self::with_hint(gl, size, usage.to_gl())
    }

    pub(crate) fn with_hint(gl: &glow::Context, size: usize, hint: u32) -> EngineResult<Self> {
        unsafe {
            let buffer = gl.create_buffer().map_err(EngineError::BufferCreation)?;

            gl.bind_buffer(glow::SHADER_STORAGE_BUFFER, Some(buffer));
            gl.buffer_data_size(glow::SHADER_STORAGE_BUFFER, size as i32, hint);
            gl.bind_buffer(glow::SHADER_STORAGE_BUFFER, None);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_buffer(buffer);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self { buffer, size })
        }
    }

    pub(crate) fn handle(&self) -> glow::NativeBuffer {
        self.buffer
    }
    pub(crate) fn size(&self) -> usize {
        self.size
    }

    pub(crate) fn validate_range(capacity: usize, offset: usize, size: usize) -> EngineResult<()> {
        if offset > capacity || size > capacity - offset {
            return Err(EngineError::ShaderStorageBufferOutOfBounds {
                offset,
                size,
                capacity,
            });
        }

        Ok(())
    }

    pub(crate) fn update(
        &self,
        gl: &glow::Context,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        Self::validate_range(self.size, offset, data.len())?;

        if data.is_empty() {
            return Ok(());
        }

        unsafe {
            gl.bind_buffer(glow::SHADER_STORAGE_BUFFER, Some(self.buffer));
            gl.buffer_sub_data_u8_slice(glow::SHADER_STORAGE_BUFFER, offset as i32, data);
            gl.bind_buffer(glow::SHADER_STORAGE_BUFFER, None);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }
        }

        Ok(())
    }

    pub(crate) fn read(
        &self,
        gl: &glow::Context,
        offset: usize,
        data: &mut [u8],
    ) -> EngineResult<()> {
        Self::validate_range(self.size, offset, data.len())?;
        super::readback::read(gl, self.buffer, offset, data)
    }

    pub(crate) fn bind(&self, gl: &glow::Context, binding: u32) {
        unsafe {
            gl.bind_buffer_base(glow::SHADER_STORAGE_BUFFER, binding, Some(self.buffer));
        }
    }

    pub(crate) fn bind_range(&self, gl: &glow::Context, binding: u32, offset: usize, size: usize) {
        unsafe {
            gl.bind_buffer_range(
                glow::SHADER_STORAGE_BUFFER,
                binding,
                Some(self.buffer),
                offset as i32,
                size as i32,
            );
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_buffer_range() {
        assert!(ShaderStorageBuffer::validate_range(1024, 0, 1024).is_ok());
    }

    #[test]
    fn partial_buffer_range() {
        assert!(ShaderStorageBuffer::validate_range(1024, 256, 512).is_ok());
    }

    #[test]
    fn invalid_buffer_range() {
        assert!(ShaderStorageBuffer::validate_range(1024, 512, 513).is_err());
    }

    #[test]
    fn invalid_offset() {
        assert!(ShaderStorageBuffer::validate_range(1024, 1025, 0).is_err());
    }

    #[test]
    fn prevent_integer_overflow() {
        assert!(ShaderStorageBuffer::validate_range(1024, 512, usize::MAX).is_err());
    }
}
