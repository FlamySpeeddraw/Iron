use std::path::Path;

use glow::HasContext;

use crate::{EngineError, EngineResult};

use crate::graphics::textures::{Texture2D, TextureConfig, TextureFormat, TextureId};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_texture_2d(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        data: &[u8],
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        let transfer = self.profiler.transfer_start();
        let texture = Texture2D::new(
            &self.gl,
            width,
            height,
            format,
            data,
            config,
            self.capabilities.max_texture_size,
        )?;

        self.profiler.record_transfer(transfer);
        self.profiler.record_texture_upload(data.len() as u64);
        self.profiler.record_resource_creation();
        Ok(self.textures.insert(texture))
    }

    pub(crate) fn create_texture_2d_from_file(
        &mut self,
        path: &Path,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        if format.is_depth() {
            return Err(EngineError::InvalidTextureFormat);
        }

        if !config.is_valid() {
            return Err(EngineError::InvalidTextureConfig);
        }

        let image = image::open(path).map_err(|source| EngineError::TextureImageLoad {
            path: path.to_path_buf(),
            source,
        })?;

        let width = image.width();
        let height = image.height();

        if width == 0
            || height == 0
            || width > self.capabilities.max_texture_size
            || height > self.capabilities.max_texture_size
        {
            return Err(EngineError::InvalidTextureDimensions { width, height });
        }

        let image = image.flipv();

        if format.is_hdr() {
            let data = match format {
                TextureFormat::Rgb16F | TextureFormat::Rgb32F => image.into_rgb32f().into_raw(),

                TextureFormat::Rgba16F | TextureFormat::Rgba32F => image.into_rgba32f().into_raw(),

                _ => {
                    return Err(EngineError::InvalidTextureFormat);
                }
            };

            return self.create_texture_2d_f32(width, height, format, &data, config);
        }

        let data = match format {
            TextureFormat::R8 => image.into_luma8().into_raw(),

            TextureFormat::Rg8 => image.into_luma_alpha8().into_raw(),

            TextureFormat::Rgb8 | TextureFormat::Srgb8 => image.into_rgb8().into_raw(),

            TextureFormat::Rgba8 | TextureFormat::Srgb8Alpha8 => image.into_rgba8().into_raw(),

            _ => {
                return Err(EngineError::InvalidTextureFormat);
            }
        };

        self.create_texture_2d(width, height, format, &data, config)
    }

    pub(crate) fn create_texture_2d_f32(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        data: &[f32],
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        if !format.is_hdr() && format != TextureFormat::Depth32F {
            return Err(EngineError::InvalidTextureFormat);
        }

        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), std::mem::size_of_val(data))
        };

        self.create_texture_2d(width, height, format, bytes, config)
    }

    pub(crate) fn texture_size(&self, id: TextureId) -> EngineResult<(u32, u32)> {
        let texture = self
            .textures
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok((texture.width(), texture.height()))
    }

    pub(crate) fn texture_format(&self, id: TextureId) -> EngineResult<TextureFormat> {
        let texture = self
            .textures
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(texture.format())
    }

    pub(crate) fn texture_config(&self, id: TextureId) -> EngineResult<TextureConfig> {
        let texture = self
            .textures
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(texture.config())
    }

    pub(in super::super) fn validate_texture_unit(&self, unit: u32) -> EngineResult<()> {
        let maximum = self.capabilities.max_combined_texture_image_units;

        if unit >= maximum {
            return Err(EngineError::InvalidTextureUnit { unit, maximum });
        }

        Ok(())
    }

    pub(in super::super) fn activate_texture_unit(&mut self, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.active_texture_unit == unit {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.active_texture(glow::TEXTURE0 + unit);
        }

        self.check_gl_error()?;

        self.active_texture_unit = unit;

        Ok(())
    }

    pub(crate) fn bind_texture(&mut self, id: TextureId, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.textures.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if let Some(sampler_id) = self.sampler_bindings[unit as usize] {
            self.validate_texture_sampler(id, sampler_id)?;
        }

        if self.texture_bindings[unit as usize] == Some(id) {
            return Ok(());
        }

        self.activate_texture_unit(unit)?;

        self.check_gl_error()?;

        let texture = self
            .textures
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        texture.bind(&self.gl);

        self.check_gl_error()?;

        self.profiler.record_texture_change();
        self.texture_bindings[unit as usize] = Some(id);

        Ok(())
    }

    pub(crate) fn unbind_texture(&mut self, unit: u32) -> EngineResult<()> {
        self.validate_texture_unit(unit)?;

        if self.texture_bindings[unit as usize].is_none() {
            return Ok(());
        }

        self.activate_texture_unit(unit)?;

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, None);
        }

        self.check_gl_error()?;

        self.profiler.record_texture_change();
        self.texture_bindings[unit as usize] = None;

        Ok(())
    }

    pub(crate) fn delete_texture(&mut self, id: TextureId) -> EngineResult<()> {
        if self.assets.textures.contains(id) {
            return Err(EngineError::AssetManagedResource);
        }

        if self
            .framebuffers
            .values()
            .any(|framebuffer| framebuffer.uses_texture(id))
        {
            return Err(EngineError::ResourceInUse);
        }

        self.destroy_texture(id)
    }

    pub(in super::super) fn destroy_texture(&mut self, id: TextureId) -> EngineResult<()> {
        if self.textures.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        if self
            .materials
            .values()
            .any(|material| material.uses_texture(id))
        {
            return Err(EngineError::ResourceInUse);
        }

        if self
            .framebuffers
            .values()
            .any(|framebuffer| framebuffer.uses_texture(id))
        {
            return Err(EngineError::ResourceInUse);
        }

        self.check_gl_error()?;

        let texture = self
            .textures
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        texture.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        for binding in &mut self.texture_bindings {
            if *binding == Some(id) {
                self.profiler.record_texture_change();
                *binding = None;
            }
        }

        self.check_gl_error()
    }

    pub(crate) fn create_empty_texture_2d(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<TextureId> {
        let levels = if config.generate_mipmaps {
            32 - width.max(height).leading_zeros()
        } else {
            1
        };

        let bytes = crate::graphics::resources::image_bytes(
            width,
            height,
            levels,
            format.bytes_per_pixel(),
        );

        self.validate_resource_allocation(bytes).map_err(|error| {
            eprintln!("[Resource Budget] {error}");
            EngineError::InvalidGraphicsResource
        })?;

        let texture = Texture2D::empty(
            &self.gl,
            width,
            height,
            format,
            config,
            self.capabilities.max_texture_size,
        )?;

        self.profiler.record_resource_creation();
        Ok(self.textures.insert(texture))
    }
}
