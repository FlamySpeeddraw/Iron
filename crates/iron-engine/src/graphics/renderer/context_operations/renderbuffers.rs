use crate::{EngineResult, RenderbufferFormat, RenderbufferId};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_renderbuffer(
        &mut self,
        width: u32,
        height: u32,
        format: RenderbufferFormat,
    ) -> EngineResult<RenderbufferId> {
        self.ensure_current();

        self.renderer.create_renderbuffer(width, height, format)
    }

    pub fn renderbuffer_size(&self, id: RenderbufferId) -> EngineResult<(u32, u32)> {
        self.renderer.renderbuffer_size(id)
    }

    pub fn renderbuffer_format(&self, id: RenderbufferId) -> EngineResult<RenderbufferFormat> {
        self.renderer.renderbuffer_format(id)
    }

    pub fn max_renderbuffer_size(&self) -> u32 {
        self.renderer.capabilities().max_renderbuffer_size
    }

    pub fn delete_renderbuffer(&mut self, id: RenderbufferId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_renderbuffer(id)
    }
}
