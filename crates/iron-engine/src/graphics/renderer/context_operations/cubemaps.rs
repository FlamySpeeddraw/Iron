use std::path::Path;

use crate::{CubemapId, EngineResult, TextureConfig, TextureFormat};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_cubemap(
        &mut self,
        size: u32,
        format: TextureFormat,
        faces: [&[u8]; 6],
        config: TextureConfig,
    ) -> EngineResult<CubemapId> {
        self.ensure_current();

        self.renderer.create_cubemap(size, format, faces, config)
    }

    pub fn create_empty_cubemap(
        &mut self,
        size: u32,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<CubemapId> {
        self.ensure_current();

        self.renderer.create_empty_cubemap(size, format, config)
    }

    pub fn cubemap_mip_levels(&self, id: CubemapId) -> EngineResult<u32> {
        self.renderer.cubemap_mip_levels(id)
    }

    pub fn generate_cubemap_mipmaps(&mut self, id: CubemapId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.generate_cubemap_mipmaps(id)
    }

    pub fn create_cubemap_from_files<P: AsRef<Path>>(
        &mut self,
        paths: [P; 6],
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<CubemapId> {
        self.ensure_current();

        let paths = std::array::from_fn(|index| paths[index].as_ref());

        self.renderer
            .create_cubemap_from_files(paths, format, config)
    }

    pub fn cubemap_size(&self, id: CubemapId) -> EngineResult<u32> {
        self.renderer.cubemap_size(id)
    }

    pub fn cubemap_format(&self, id: CubemapId) -> EngineResult<TextureFormat> {
        self.renderer.cubemap_format(id)
    }

    pub fn cubemap_config(&self, id: CubemapId) -> EngineResult<TextureConfig> {
        self.renderer.cubemap_config(id)
    }

    pub fn max_cubemap_size(&self) -> u32 {
        self.renderer.capabilities().max_cubemap_size
    }

    pub fn bind_cubemap(&mut self, id: CubemapId, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_cubemap(id, unit)
    }

    pub fn unbind_cubemap(&mut self, unit: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_cubemap(unit)
    }

    pub fn delete_cubemap(&mut self, id: CubemapId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_cubemap(id)
    }
}
