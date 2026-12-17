use crate::{EngineResult, FramebufferConfig, FramebufferId};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_framebuffer(&mut self, config: FramebufferConfig) -> EngineResult<FramebufferId> {
        self.ensure_current();

        self.renderer.create_framebuffer(config)
    }

    pub fn framebuffer_config(&self, id: FramebufferId) -> EngineResult<&FramebufferConfig> {
        self.renderer.framebuffer_config(id)
    }

    pub fn framebuffer_dimensions(&self, id: FramebufferId) -> EngineResult<(u32, u32)> {
        self.renderer.framebuffer_size(id)
    }

    pub fn active_framebuffer(&self) -> Option<FramebufferId> {
        self.renderer.active_framebuffer()
    }

    pub fn bind_framebuffer(&mut self, id: FramebufferId) -> EngineResult<()> {
        self.ensure_current();

        let (width, height) = self.renderer.framebuffer_size(id)?;

        self.renderer.bind_framebuffer(id)?;

        self.renderer
            .set_viewport(0, 0, width as i32, height as i32);

        Ok(())
    }

    pub fn unbind_framebuffer(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_framebuffer()?;

        let (width, height) = self.framebuffer_size();

        self.renderer.set_viewport(0, 0, width, height);

        Ok(())
    }

    pub fn render_target_size(&self) -> EngineResult<(i32, i32)> {
        match self.active_framebuffer() {
            Some(id) => {
                let (width, height) = self.renderer.framebuffer_size(id)?;

                Ok((width as i32, height as i32))
            }

            None => Ok(self.framebuffer_size()),
        }
    }

    pub fn render_target_aspect_ratio(&self) -> EngineResult<f32> {
        let (width, height) = self.render_target_size()?;

        if width <= 0 || height <= 0 {
            return Ok(1.0);
        }

        Ok(width as f32 / height as f32)
    }

    pub fn max_color_attachments(&self) -> u32 {
        self.renderer.capabilities().max_color_attachments
    }

    pub fn max_draw_buffers(&self) -> u32 {
        self.renderer.capabilities().max_draw_buffers
    }

    pub fn blit_framebuffer_to_default(&mut self, id: FramebufferId) -> EngineResult<()> {
        self.ensure_current();

        let (width, height) = self.framebuffer_size();

        self.renderer.blit_framebuffer_to_default(id, width, height)
    }

    pub fn delete_framebuffer(&mut self, id: FramebufferId) -> EngineResult<()> {
        self.ensure_current();

        let was_active = self.active_framebuffer() == Some(id);

        self.renderer.delete_framebuffer(id)?;

        if was_active {
            let (width, height) = self.framebuffer_size();

            self.renderer.set_viewport(0, 0, width, height);
        }

        Ok(())
    }
}
