use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::resources::ResourceId,
};

use super::BufferUsage;

pub enum UniformBufferResource {}

pub type UniformBufferId = ResourceId<UniformBufferResource>;

pub(crate) struct UniformBuffer {
    buffer: glow::NativeBuffer,
    size: usize,
}

impl UniformBuffer {
    pub(crate) fn new(gl: &glow::Context, size: usize, usage: BufferUsage) -> EngineResult<Self> {
        Self::with_hint(gl, size, usage.to_gl())
    }

    pub(crate) fn with_hint(gl: &glow::Context, size: usize, hint: u32) -> EngineResult<Self> {
        unsafe {
            let buffer = gl.create_buffer().map_err(EngineError::BufferCreation)?;

            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(buffer));
            gl.buffer_data_size(glow::UNIFORM_BUFFER, size as i32, hint);

            let error = gl.get_error();

            gl.bind_buffer(glow::UNIFORM_BUFFER, None);

            if error != glow::NO_ERROR {
                gl.delete_buffer(buffer);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self { buffer, size })
        }
    }

    pub(crate) fn size(&self) -> usize {
        self.size
    }

    pub(crate) fn validate_range(capacity: usize, offset: usize, size: usize) -> EngineResult<()> {
        if offset > capacity || size > capacity - offset {
            return Err(EngineError::UniformBufferOutOfBounds {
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
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.buffer));
            gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, offset as i32, data);

            let error = gl.get_error();

            gl.bind_buffer(glow::UNIFORM_BUFFER, None);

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
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, binding, Some(self.buffer));
        }
    }

    pub(crate) fn bind_range(&self, gl: &glow::Context, binding: u32, offset: usize, size: usize) {
        unsafe {
            gl.bind_buffer_range(
                glow::UNIFORM_BUFFER,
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
    fn full_buffer_update() {
        assert!(UniformBuffer::validate_range(128, 0, 128).is_ok());
    }

    #[test]
    fn partial_buffer_update() {
        assert!(UniformBuffer::validate_range(128, 64, 32).is_ok());
    }

    #[test]
    fn invalid_offset() {
        assert!(UniformBuffer::validate_range(128, 129, 1).is_err());
    }

    #[test]
    fn invalid_update_size() {
        assert!(UniformBuffer::validate_range(128, 64, 65).is_err());
    }

    #[test]
    fn empty_update_at_end() {
        assert!(UniformBuffer::validate_range(128, 128, 0).is_ok());
    }

    #[test]
    fn prevent_integer_overflow() {
        assert!(UniformBuffer::validate_range(128, 64, usize::MAX).is_err());
    }
}
