use glow::HasContext;

use crate::{EngineError, EngineResult, ScissorRect, Viewport};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn viewport(&self) -> Option<Viewport> {
        self.viewport
    }

    pub(crate) fn scissor_rect(&self) -> Option<ScissorRect> {
        self.scissor_rect
    }

    pub(crate) fn is_scissor_enabled(&self) -> bool {
        self.scissor_rect.is_some()
    }

    pub(crate) fn set_viewport(&mut self, viewport: Viewport) -> EngineResult<()> {
        if !viewport.is_valid() {
            return Err(EngineError::InvalidViewport);
        }

        if viewport.width > self.capabilities.max_viewport_width
            || viewport.height > self.capabilities.max_viewport_height
        {
            return Err(EngineError::ViewportTooLarge);
        }

        if self.viewport == Some(viewport) {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl
                .viewport(viewport.x, viewport.y, viewport.width, viewport.height);
        }

        self.check_gl_error()?;

        self.viewport = Some(viewport);

        Ok(())
    }

    pub(crate) fn set_scissor_rect(&mut self, rect: ScissorRect) -> EngineResult<()> {
        if !rect.is_valid() {
            return Err(EngineError::InvalidScissorRect);
        }

        if self.scissor_rect == Some(rect) {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.scissor(rect.x, rect.y, rect.width, rect.height);
        }

        self.check_gl_error()?;

        if self.scissor_rect.is_none() {
            unsafe {
                self.gl.enable(glow::SCISSOR_TEST);
            }

            self.check_gl_error()?;
        }

        self.scissor_rect = Some(rect);

        Ok(())
    }

    pub(crate) fn disable_scissor(&mut self) -> EngineResult<()> {
        if self.scissor_rect.is_none() {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.disable(glow::SCISSOR_TEST);
        }

        self.check_gl_error()?;

        self.scissor_rect = None;

        Ok(())
    }

    pub(crate) fn restore_scissor(&mut self, rect: Option<ScissorRect>) -> EngineResult<()> {
        match rect {
            Some(rect) => self.set_scissor_rect(rect),
            None => self.disable_scissor(),
        }
    }
}
