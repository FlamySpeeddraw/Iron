use std::path::Path;

use glow::HasContext;

use crate::{
    CubemapFace, CubemapId, EngineError, EngineResult, TextureConfig, TextureFormat,
    graphics::textures::TextureCube,
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_cubemap(
        &mut self,
        size: u32,
        format: TextureFormat,
        faces: [&[u8]; 6],
        config: TextureConfig,
    ) -> EngineResult<CubemapId> {
        self.check_image_budget(size, size, format, config.generate_mipmaps, 6)?;
        let transfer = self.profiler.transfer_start();
        let cubemap = TextureCube::new(
            &self.gl,
            size,
            format,
            faces,
            config,
            self.capabilities.max_cubemap_size,
        )?;

        self.profiler.record_transfer(transfer);
        self.profiler
            .record_texture_upload(faces.iter().map(|face| face.len() as u64).sum());
        self.profiler.record_resource_creation();
        Ok(self.cubemaps.insert(cubemap))
    }

    pub(crate) fn create_empty_cubemap(
        &mut self,
        size: u32,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<CubemapId> {
        self.check_image_budget(size, size, format, config.generate_mipmaps, 6)?;
        let cubemap = TextureCube::empty(
            &self.gl,
            size,
            format,
            config,
            self.capabilities.max_cubemap_size,
        )?;

        self.profiler.record_resource_creation();
        Ok(self.cubemaps.insert(cubemap))
    }

    pub(crate) fn cubemap_mip_levels(&self, id: CubemapId) -> EngineResult<u32> {
        self.cubemaps
            .get(id)
            .map(TextureCube::mip_levels)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn generate_cubemap_mipmaps(&mut self, id: CubemapId) -> EngineResult<()> {
        let cubemap = self
            .cubemaps
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if !cubemap.config().generate_mipmaps {
            return Err(EngineError::InvalidTextureConfig);
        }

        self.check_gl_error()?;

        unsafe {
            let previous = self
                .gl
                .get_parameter_texture(glow::TEXTURE_BINDING_CUBE_MAP);

            cubemap.bind(&self.gl);

            self.gl.generate_mipmap(glow::TEXTURE_CUBE_MAP);

            self.gl.bind_texture(glow::TEXTURE_CUBE_MAP, previous);
        }

        self.check_gl_error()
    }

    pub(crate) fn create_cubemap_from_files(
        &mut self,
        paths: [&Path; 6],
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<CubemapId> {
        if format.is_depth() || format.is_hdr() {
            return Err(EngineError::InvalidTextureFormat);
        }

        if !config.is_valid() {
            return Err(EngineError::InvalidTextureConfig);
        }

        let mut faces: [Vec<u8>; 6] = std::array::from_fn(|_| Vec::new());

        let mut size = 0;

        for face in CubemapFace::ALL {
            let index = face.index();
            let path = paths[index];

            let image = image::open(path).map_err(|source| EngineError::TextureImageLoad {
                path: path.to_path_buf(),
                source,
            })?;

            let width = image.width();
            let height = image.height();

            if index == 0 {
                size = width;
            }

            if width != size || height != size {
                return Err(EngineError::InvalidCubemapFaceDimensions {
                    face,
                    expected: size,
                    width,
                    height,
                });
            }

            if size == 0 || size > self.capabilities.max_cubemap_size {
                return Err(EngineError::InvalidTextureDimensions { width, height });
            }

            faces[index] = match format {
                TextureFormat::R8 => image.into_luma8().into_raw(),

                TextureFormat::Rg8 => image.into_luma_alpha8().into_raw(),

                TextureFormat::Rgb8 | TextureFormat::Srgb8 => image.into_rgb8().into_raw(),

                TextureFormat::Rgba8 | TextureFormat::Srgb8Alpha8 => image.into_rgba8().into_raw(),

                _ => {
                    return Err(EngineError::InvalidTextureFormat);
                }
            };
        }

        let data = std::array::from_fn(|index| faces[index].as_slice());

        self.create_cubemap(size, format, data, config)
    }

    pub(crate) fn cubemap_size(&self, id: CubemapId) -> EngineResult<u32> {
        self.cubemaps
            .get(id)
            .map(TextureCube::size)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn cubemap_format(&self, id: CubemapId) -> EngineResult<TextureFormat> {
        self.cubemaps
            .get(id)
            .map(TextureCube::format)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn cubemap_config(&self, id: CubemapId) -> EngineResult<TextureConfig> {
        self.cubemaps
            .get(id)
            .map(TextureCube::config)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn bind_cubemap(&mut self, id: CubemapId, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.cubemaps.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        self.unbind_sampler(unit)?;

        if self.cubemap_bindings[unit as usize] == Some(id) {
            return Ok(());
        }

        self.activate_texture_unit(unit)?;
        self.check_gl_error()?;

        self.cubemaps
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .bind(&self.gl);

        self.check_gl_error()?;

        self.profiler.record_texture_change();
        self.cubemap_bindings[unit as usize] = Some(id);

        Ok(())
    }

    pub(crate) fn unbind_cubemap(&mut self, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.cubemap_bindings[unit as usize].is_none() {
            return Ok(());
        }

        self.activate_texture_unit(unit)?;
        self.check_gl_error()?;

        unsafe {
            self.gl.bind_texture(glow::TEXTURE_CUBE_MAP, None);
        }

        self.check_gl_error()?;

        self.profiler.record_texture_change();
        self.cubemap_bindings[unit as usize] = None;

        Ok(())
    }

    pub(crate) fn delete_cubemap(&mut self, id: CubemapId) -> EngineResult<()> {
        if self.cubemaps.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        self.check_gl_error()?;

        let cubemap = self
            .cubemaps
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        cubemap.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        for binding in &mut self.cubemap_bindings {
            if *binding == Some(id) {
                self.profiler.record_texture_change();
                *binding = None;
            }
        }

        self.check_gl_error()
    }
}
