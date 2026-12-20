use crate::{CubemapId, EngineResult, TextureId};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn bind_texture_image(&mut self, id: TextureId, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_texture_image(id, unit)
    }

    pub fn bind_cubemap_image(&mut self, id: CubemapId, unit: u32, level: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_cubemap_image(id, unit, level)
    }

    pub fn unbind_image(&mut self, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_image(unit)
    }

    pub fn image_memory_barrier(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.image_memory_barrier()
    }
}
