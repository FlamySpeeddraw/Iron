use crate::{EngineError, EngineResult, ScissorRect, Viewport};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn viewport(&self) -> Option<Viewport> {
        self.renderer.viewport()
    }

    pub fn viewport_aspect_ratio(&self) -> f32 {
        self.viewport()
            .map(|viewport| viewport.aspect_ratio())
            .unwrap_or_else(|| self.aspect_ratio())
    }

    pub fn max_viewport_size(&self) -> (i32, i32) {
        (
            self.capabilities().max_viewport_width,
            self.capabilities().max_viewport_height,
        )
    }

    pub fn set_viewport(&mut self, x: i32, y: i32, width: i32, height: i32) -> EngineResult<()> {
        self.apply_viewport(Viewport::new(x, y, width, height))
    }

    pub fn apply_viewport(&mut self, viewport: Viewport) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_viewport(viewport)
    }

    pub fn reset_viewport(&mut self) -> EngineResult<()> {
        let (width, height) = match self.active_framebuffer() {
            Some(id) => {
                let (width, height) = self.framebuffer_dimensions(id)?;

                (width as i32, height as i32)
            }

            None => self.framebuffer_size(),
        };

        self.apply_viewport(Viewport::full(width, height))
    }

    pub fn scissor_rect(&self) -> Option<ScissorRect> {
        self.renderer.scissor_rect()
    }

    pub fn is_scissor_enabled(&self) -> bool {
        self.renderer.is_scissor_enabled()
    }

    pub fn set_scissor_rect(&mut self, rect: ScissorRect) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_scissor_rect(rect)
    }

    pub fn disable_scissor(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.disable_scissor()
    }

    pub fn restore_scissor(&mut self, rect: Option<ScissorRect>) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.restore_scissor(rect)
    }

    pub fn clear_region(&mut self, rect: ScissorRect) -> EngineResult<()> {
        if !rect.is_valid() {
            return Err(EngineError::InvalidScissorRect);
        }

        let previous = self.scissor_rect();

        self.set_scissor_rect(rect)?;

        self.clear();

        self.restore_scissor(previous)
    }

    pub fn with_viewport<F>(&mut self, viewport: Viewport, render: F) -> EngineResult<()>
    where
        F: FnOnce(&mut Self) -> EngineResult<()>,
    {
        let previous_viewport = self.viewport();
        let previous_scissor = self.scissor_rect();

        self.apply_viewport(viewport)?;

        if let Err(error) = self.set_scissor_rect(viewport.into()) {
            let _ = match previous_viewport {
                Some(previous) => self.apply_viewport(previous),
                None => self.reset_viewport(),
            };

            return Err(error);
        }

        let result = render(self);

        let restore_scissor = self.restore_scissor(previous_scissor);

        let restore_viewport = match previous_viewport {
            Some(previous) => self.apply_viewport(previous),
            None => self.reset_viewport(),
        };

        result.and(restore_scissor).and(restore_viewport)
    }
}
