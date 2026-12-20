use std::path::Path;

use crate::EngineResult;

use crate::graphics::textures::{TextureConfig, TextureFormat, TextureId};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn max_texture_size(&self) -> u32 {
        self.renderer.capabilities().max_texture_size
    }

    pub fn max_texture_units(&self) -> u32 {
        self.renderer
            .capabilities()
            .max_combined_texture_image_units
    }

    pub fn max_fragment_texture_units(&self) -> u32 {
        self.renderer
            .capabilities()
            .max_fragment_texture_image_units
    }

    pub fn create_texture_2d(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        data: &[u8],
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        self.ensure_current();

        self.renderer
            .create_texture_2d(width, height, format, data, config)
    }

    pub fn create_texture_2d_f32(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        data: &[f32],
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        self.ensure_current();

        self.renderer
            .create_texture_2d_f32(width, height, format, data, config)
    }

    pub fn create_texture_2d_from_file(
        &mut self,
        path: impl AsRef<Path>,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        let path = path.as_ref();

        self.ensure_current();

        self.renderer
            .create_texture_2d_from_file(path, format, config)
    }

    pub fn texture_size(&self, id: TextureId) -> EngineResult<(u32, u32)> {
        self.renderer.texture_size(id)
    }

    pub fn texture_format(&self, id: TextureId) -> EngineResult<TextureFormat> {
        self.renderer.texture_format(id)
    }

    pub fn texture_config(&self, id: TextureId) -> EngineResult<TextureConfig> {
        self.renderer.texture_config(id)
    }

    pub fn bind_texture(&mut self, id: TextureId, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_texture(id, unit)
    }

    pub fn unbind_texture(&mut self, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_texture(unit)
    }

    pub fn delete_texture(&mut self, id: TextureId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_texture(id)
    }

    pub fn create_empty_texture_2d(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        self.ensure_current();

        self.renderer
            .create_empty_texture_2d(width, height, format, config)
    }
}
