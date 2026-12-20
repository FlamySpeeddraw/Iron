use glow::HasContext;

use crate::{CubemapId, EngineError, EngineResult, TextureFormat, TextureId};

use super::super::Renderer;

impl Renderer {
    fn validate_image_unit(&self, unit: u32) -> EngineResult<()> {
        let maximum = unsafe { self.gl.get_parameter_i32(glow::MAX_IMAGE_UNITS) } as u32;

        if unit >= maximum {
            return Err(EngineError::InvalidTextureUnit { unit, maximum });
        }

        Ok(())
    }

    fn image_format(format: TextureFormat) -> EngineResult<u32> {
        match format {
            TextureFormat::R16F
            | TextureFormat::Rg16F
            | TextureFormat::Rgba16F
            | TextureFormat::R32F
            | TextureFormat::Rg32F
            | TextureFormat::Rgba32F
            | TextureFormat::R8
            | TextureFormat::Rg8
            | TextureFormat::Rgba8 => Ok(format.internal_format() as u32),

            _ => Err(EngineError::InvalidTextureFormat),
        }
    }

    pub(crate) fn bind_texture_image(&mut self, id: TextureId, unit: u32) -> EngineResult<()> {
        self.validate_image_unit(unit)?;

        let texture = self
            .textures
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let format = Self::image_format(texture.format())?;

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_image_texture(
                unit,
                Some(texture.handle()),
                0,
                false,
                0,
                glow::WRITE_ONLY,
                format,
            );
        }

        self.check_gl_error()
    }

    pub(crate) fn bind_cubemap_image(
        &mut self,
        id: CubemapId,
        unit: u32,
        level: u32,
    ) -> EngineResult<()> {
        self.validate_image_unit(unit)?;

        let cubemap = self
            .cubemaps
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if level >= cubemap.mip_levels() {
            return Err(EngineError::InvalidTextureConfig);
        }

        let format = Self::image_format(cubemap.format())?;

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_image_texture(
                unit,
                Some(cubemap.handle()),
                level as i32,
                true,
                0,
                glow::WRITE_ONLY,
                format,
            );
        }

        self.check_gl_error()
    }

    pub(crate) fn unbind_image(&mut self, unit: u32) -> EngineResult<()> {
        self.validate_image_unit(unit)?;

        unsafe {
            self.gl
                .bind_image_texture(unit, None, 0, false, 0, glow::WRITE_ONLY, glow::RGBA16F);
        }

        self.check_gl_error()
    }

    pub(crate) fn image_memory_barrier(&mut self) -> EngineResult<()> {
        unsafe {
            self.gl.memory_barrier(
                glow::SHADER_IMAGE_ACCESS_BARRIER_BIT
                    | glow::TEXTURE_FETCH_BARRIER_BIT
                    | glow::TEXTURE_UPDATE_BARRIER_BIT,
            );
        }

        self.check_gl_error()
    }
}
