use glow::HasContext;

use crate::{
    EngineError, EngineResult,
    graphics::{resources::ResourceId, textures::TextureId},
};

use super::{FramebufferConfig, RenderbufferFormat, RenderbufferId};

pub enum FramebufferResource {}

pub type FramebufferId = ResourceId<FramebufferResource>;

pub(crate) struct Framebuffer {
    handle: glow::NativeFramebuffer,
    width: u32,
    height: u32,
    config: FramebufferConfig,
}

impl Framebuffer {
    pub(crate) fn new(
        gl: &glow::Context,
        width: u32,
        height: u32,
        config: FramebufferConfig,
        colors: &[glow::NativeTexture],
        depth: Option<(glow::NativeRenderbuffer, RenderbufferFormat)>,
        depth_texture: Option<glow::NativeTexture>,
    ) -> EngineResult<Self> {
        if depth.is_some() && depth_texture.is_some() {
            return Err(EngineError::ConflictingDepthAttachments);
        }

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }

            let handle = gl
                .create_framebuffer()
                .map_err(EngineError::FramebufferCreation)?;

            let previous_draw = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);

            let previous_read = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(handle));

            let mut draw_buffers = Vec::with_capacity(colors.len());

            for (index, texture) in colors.iter().enumerate() {
                let attachment = glow::COLOR_ATTACHMENT0 + index as u32;

                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    attachment,
                    glow::TEXTURE_2D,
                    Some(*texture),
                    0,
                );

                draw_buffers.push(attachment);
            }

            if let Some((renderbuffer, format)) = depth {
                gl.framebuffer_renderbuffer(
                    glow::FRAMEBUFFER,
                    format.attachment(),
                    glow::RENDERBUFFER,
                    Some(renderbuffer),
                );
            }

            if let Some(texture) = depth_texture {
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::DEPTH_ATTACHMENT,
                    glow::TEXTURE_2D,
                    Some(texture),
                    0,
                );
            }

            if draw_buffers.is_empty() {
                gl.draw_buffers(&[glow::NONE]);
                gl.read_buffer(glow::NONE);
            } else {
                gl.draw_buffers(&draw_buffers);
                gl.read_buffer(glow::COLOR_ATTACHMENT0);
            }

            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);

            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, previous_draw);

            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, previous_read);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_framebuffer(handle);

                return Err(EngineError::OpenGlError(error));
            }

            if status != glow::FRAMEBUFFER_COMPLETE {
                gl.delete_framebuffer(handle);

                return Err(EngineError::IncompleteFramebuffer(status));
            }

            Ok(Self {
                handle,
                width,
                height,
                config,
            })
        }
    }

    pub(crate) fn handle(&self) -> glow::NativeFramebuffer {
        self.handle
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub(crate) fn config(&self) -> &FramebufferConfig {
        &self.config
    }

    pub(crate) fn uses_texture(&self, id: TextureId) -> bool {
        self.config.color_attachments.contains(&id)
            || self.config.depth_texture_attachment == Some(id)
    }

    pub(crate) fn uses_renderbuffer(&self, id: RenderbufferId) -> bool {
        self.config.depth_attachment == Some(id)
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.handle));
        }
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.handle);
        }
    }
}
