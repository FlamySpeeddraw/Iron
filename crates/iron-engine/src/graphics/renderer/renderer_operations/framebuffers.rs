use std::collections::HashSet;

use glow::HasContext;

use crate::{
    EngineError, EngineResult, FramebufferConfig, FramebufferId,
    graphics::framebuffers::Framebuffer,
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_framebuffer(
        &mut self,
        config: FramebufferConfig,
    ) -> EngineResult<FramebufferId> {
        if config.is_empty() {
            return Err(EngineError::EmptyFramebuffer);
        }

        if config.has_conflicting_depth_attachments() {
            return Err(EngineError::ConflictingDepthAttachments);
        }

        let maximum = self
            .capabilities
            .max_color_attachments
            .min(self.capabilities.max_draw_buffers) as usize;

        if config.color_attachment_count() > maximum {
            return Err(EngineError::TooManyColorAttachments {
                requested: config.color_attachment_count(),
                maximum,
            });
        }

        let mut size = None;
        let mut unique = HashSet::new();
        let mut colors = Vec::with_capacity(config.color_attachment_count());

        for &id in &config.color_attachments {
            if !unique.insert(id) {
                return Err(EngineError::DuplicateFramebufferAttachment);
            }

            let texture = self
                .textures
                .get(id)
                .ok_or(EngineError::InvalidGraphicsResource)?;

            if !texture.format().is_color() {
                return Err(EngineError::InvalidFramebufferAttachmentFormat);
            }

            let dimensions = (texture.width(), texture.height());

            Self::validate_attachment_size(&mut size, dimensions)?;

            colors.push(texture.handle());
        }

        let depth = match config.depth_attachment {
            Some(id) => {
                let renderbuffer = self
                    .renderbuffers
                    .get(id)
                    .ok_or(EngineError::InvalidGraphicsResource)?;

                Self::validate_attachment_size(&mut size, renderbuffer.size())?;

                Some((renderbuffer.handle(), renderbuffer.format()))
            }

            None => None,
        };

        let depth_texture = match config.depth_texture_attachment {
            Some(id) => {
                if !unique.insert(id) {
                    return Err(EngineError::DuplicateFramebufferAttachment);
                }

                let texture = self
                    .textures
                    .get(id)
                    .ok_or(EngineError::InvalidGraphicsResource)?;

                if !texture.format().is_depth() {
                    return Err(EngineError::InvalidFramebufferAttachmentFormat);
                }

                Self::validate_attachment_size(&mut size, (texture.width(), texture.height()))?;

                Some(texture.handle())
            }

            None => None,
        };

        let (width, height) = size.ok_or(EngineError::EmptyFramebuffer)?;

        let framebuffer = Framebuffer::new(
            &self.gl,
            width,
            height,
            config,
            &colors,
            depth,
            depth_texture,
        )?;

        self.profiler.record_resource_creation();
        Ok(self.framebuffers.insert(framebuffer))
    }

    fn validate_attachment_size(
        size: &mut Option<(u32, u32)>,
        dimensions: (u32, u32),
    ) -> EngineResult<()> {
        match *size {
            Some(expected) if expected != dimensions => {
                Err(EngineError::FramebufferAttachmentSizeMismatch)
            }

            Some(_) => Ok(()),

            None => {
                *size = Some(dimensions);
                Ok(())
            }
        }
    }

    pub(crate) fn framebuffer_size(&self, id: FramebufferId) -> EngineResult<(u32, u32)> {
        self.framebuffers
            .get(id)
            .map(Framebuffer::size)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn framebuffer_config(&self, id: FramebufferId) -> EngineResult<&FramebufferConfig> {
        self.framebuffers
            .get(id)
            .map(Framebuffer::config)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn active_framebuffer(&self) -> Option<FramebufferId> {
        self.active_framebuffer
    }

    pub(crate) fn bind_framebuffer(&mut self, id: FramebufferId) -> EngineResult<()> {
        let framebuffer = self
            .framebuffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if self.active_framebuffer == Some(id) {
            return Ok(());
        }

        self.check_gl_error()?;

        framebuffer.bind(&self.gl);

        self.check_gl_error()?;

        self.active_framebuffer = Some(id);

        Ok(())
    }

    pub(crate) fn unbind_framebuffer(&mut self) -> EngineResult<()> {
        if self.active_framebuffer.is_none() {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }

        self.check_gl_error()?;

        self.active_framebuffer = None;

        Ok(())
    }

    pub(crate) fn delete_framebuffer(&mut self, id: FramebufferId) -> EngineResult<()> {
        if self.framebuffers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if self.active_framebuffer == Some(id) {
            self.unbind_framebuffer()?;
        }

        self.check_gl_error()?;

        let framebuffer = self
            .framebuffers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        framebuffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        self.check_gl_error()
    }

    pub(crate) fn blit_framebuffer_to_default(
        &mut self,
        id: FramebufferId,
        width: i32,
        height: i32,
    ) -> EngineResult<()> {
        if width <= 0 || height <= 0 {
            return Err(EngineError::InvalidFramebufferDimensions {
                width: width.max(0) as u32,
                height: height.max(0) as u32,
            });
        }

        let framebuffer = self
            .framebuffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if framebuffer.config().color_attachments.is_empty() {
            return Err(EngineError::EmptyFramebuffer);
        }

        let (source_width, source_height) = framebuffer.size();

        self.check_gl_error()?;

        unsafe {
            let previous_read = self
                .gl
                .get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);

            let previous_draw = self
                .gl
                .get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);

            self.gl
                .bind_framebuffer(glow::READ_FRAMEBUFFER, Some(framebuffer.handle()));

            self.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);

            self.gl.blit_framebuffer(
                0,
                0,
                source_width as i32,
                source_height as i32,
                0,
                0,
                width,
                height,
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );

            self.gl
                .bind_framebuffer(glow::READ_FRAMEBUFFER, previous_read);

            self.gl
                .bind_framebuffer(glow::DRAW_FRAMEBUFFER, previous_draw);
        }

        self.check_gl_error()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_attachment_size() {
        let mut size = None;

        assert!(Renderer::validate_attachment_size(&mut size, (1280, 720),).is_ok());

        assert_eq!(size, Some((1280, 720)));
    }

    #[test]
    fn matching_attachment_size() {
        let mut size = Some((1280, 720));

        assert!(Renderer::validate_attachment_size(&mut size, (1280, 720),).is_ok());
    }

    #[test]
    fn mismatching_attachment_size() {
        let mut size = Some((1280, 720));

        assert!(matches!(
            Renderer::validate_attachment_size(&mut size, (640, 480),),
            Err(EngineError::FramebufferAttachmentSizeMismatch),
        ));

        assert_eq!(size, Some((1280, 720)));
    }

    #[test]
    fn empty_framebuffer_config() {
        let config = FramebufferConfig::default();

        assert!(config.is_empty());
        assert_eq!(config.color_attachment_count(), 0);
    }
}
