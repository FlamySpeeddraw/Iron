use glow::HasContext;

use crate::{EngineError, EngineResult, graphics::resources::ResourceId};

use super::RenderbufferFormat;

pub enum RenderbufferResource {}

pub type RenderbufferId = ResourceId<RenderbufferResource>;

pub(crate) struct Renderbuffer {
    handle: glow::NativeRenderbuffer,
    width: u32,
    height: u32,
    format: RenderbufferFormat,
}

impl Renderbuffer {
    pub(crate) fn new(
        gl: &glow::Context,
        width: u32,
        height: u32,
        format: RenderbufferFormat,
        max_size: u32,
    ) -> EngineResult<Self> {
        if width == 0
            || height == 0
            || width > max_size
            || height > max_size
            || width > i32::MAX as u32
            || height > i32::MAX as u32
        {
            return Err(EngineError::InvalidFramebufferDimensions { width, height });
        }

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }

            let handle = gl
                .create_renderbuffer()
                .map_err(EngineError::RenderbufferCreation)?;

            let previous = gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING);

            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(handle));

            gl.renderbuffer_storage(
                glow::RENDERBUFFER,
                format.internal_format(),
                width as i32,
                height as i32,
            );

            gl.bind_renderbuffer(glow::RENDERBUFFER, previous);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_renderbuffer(handle);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self {
                handle,
                width,
                height,
                format,
            })
        }
    }

    pub(crate) fn handle(&self) -> glow::NativeRenderbuffer {
        self.handle
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub(crate) fn format(&self) -> RenderbufferFormat {
        self.format
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_renderbuffer(self.handle);
        }
    }
}
