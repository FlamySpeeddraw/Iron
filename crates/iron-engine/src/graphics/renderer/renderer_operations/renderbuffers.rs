use crate::{
    EngineError, EngineResult, RenderbufferFormat, RenderbufferId,
    graphics::framebuffers::Renderbuffer,
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_renderbuffer(
        &mut self,
        width: u32,
        height: u32,
        format: RenderbufferFormat,
    ) -> EngineResult<RenderbufferId> {
        self.check_budget(crate::graphics::resources::image_bytes(
            width,
            height,
            1,
            format.bytes_per_pixel(),
        ))?;
        let renderbuffer = Renderbuffer::new(
            &self.gl,
            width,
            height,
            format,
            self.capabilities.max_renderbuffer_size,
        )?;

        self.profiler.record_resource_creation();
        Ok(self.renderbuffers.insert(renderbuffer))
    }

    pub(crate) fn renderbuffer_size(&self, id: RenderbufferId) -> EngineResult<(u32, u32)> {
        self.renderbuffers
            .get(id)
            .map(Renderbuffer::size)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn renderbuffer_format(
        &self,
        id: RenderbufferId,
    ) -> EngineResult<RenderbufferFormat> {
        self.renderbuffers
            .get(id)
            .map(Renderbuffer::format)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn delete_renderbuffer(&mut self, id: RenderbufferId) -> EngineResult<()> {
        if self.renderbuffers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if self
            .framebuffers
            .values()
            .any(|framebuffer| framebuffer.uses_renderbuffer(id))
        {
            return Err(EngineError::ResourceInUse);
        }

        self.check_gl_error()?;

        let renderbuffer = self
            .renderbuffers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        renderbuffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        self.check_gl_error()
    }
}
