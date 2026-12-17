use glow::HasContext;

use crate::{EngineError, EngineResult};

use super::{TextureConfig, TextureFormat};

pub(crate) struct Texture2D {
    texture: glow::NativeTexture,
    width: u32,
    height: u32,
    format: TextureFormat,
    config: TextureConfig,
}

impl Texture2D {
    pub(crate) fn new(
        gl: &glow::Context,
        width: u32,
        height: u32,
        format: TextureFormat,
        data: &[u8],
        config: TextureConfig,
        max_texture_size: u32,
    ) -> EngineResult<Self> {
        Self::validate(width, height, format, data, config, max_texture_size)?;

        unsafe {
            let previous_error = gl.get_error();

            if previous_error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(previous_error));
            }

            let texture = gl.create_texture().map_err(EngineError::TextureCreation)?;

            let previous_binding = gl.get_parameter_texture(glow::TEXTURE_BINDING_2D);

            let previous_alignment = gl.get_parameter_i32(glow::UNPACK_ALIGNMENT);

            gl.bind_texture(glow::TEXTURE_2D, Some(texture));

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);

            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                format.internal_format(),
                width as i32,
                height as i32,
                0,
                format.pixel_format(),
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(data)),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                config.min_filter.to_gl(),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                config.mag_filter.to_gl(),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                config.wrap_s.to_gl(),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                config.wrap_t.to_gl(),
            );

            if config.generate_mipmaps {
                gl.generate_mipmap(glow::TEXTURE_2D);
            }

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, previous_alignment);

            gl.bind_texture(glow::TEXTURE_2D, previous_binding);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_texture(texture);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self {
                texture,
                width,
                height,
                format,
                config,
            })
        }
    }

    fn validate(
        width: u32,
        height: u32,
        format: TextureFormat,
        data: &[u8],
        config: TextureConfig,
        max_texture_size: u32,
    ) -> EngineResult<()> {
        if width == 0
            || height == 0
            || width > max_texture_size
            || height > max_texture_size
            || width > i32::MAX as u32
            || height > i32::MAX as u32
        {
            return Err(EngineError::InvalidTextureDimensions { width, height });
        }

        if !config.is_valid() {
            return Err(EngineError::InvalidTextureConfig);
        }

        let expected = format
            .data_size(width, height)
            .ok_or(EngineError::TextureSizeOverflow)?;

        if data.len() != expected {
            return Err(EngineError::InvalidTextureDataSize {
                expected,
                received: data.len(),
            });
        }

        Ok(())
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn height(&self) -> u32 {
        self.height
    }

    pub(crate) fn format(&self) -> TextureFormat {
        self.format
    }

    pub(crate) fn config(&self) -> TextureConfig {
        self.config
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
        }
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.texture);
        }
    }

    pub(crate) fn handle(&self) -> glow::NativeTexture {
        self.texture
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_texture() {
        assert!(
            Texture2D::validate(
                2,
                2,
                TextureFormat::Rgba8,
                &[0; 16],
                TextureConfig::default(),
                4096,
            )
            .is_ok()
        );
    }

    #[test]
    fn zero_dimensions() {
        assert!(
            Texture2D::validate(
                0,
                2,
                TextureFormat::Rgba8,
                &[],
                TextureConfig::default(),
                4096,
            )
            .is_err()
        );
    }

    #[test]
    fn excessive_dimensions() {
        assert!(
            Texture2D::validate(
                8192,
                8192,
                TextureFormat::Rgba8,
                &[],
                TextureConfig::default(),
                4096,
            )
            .is_err()
        );
    }

    #[test]
    fn insufficient_data() {
        assert!(
            Texture2D::validate(
                2,
                2,
                TextureFormat::Rgba8,
                &[0; 12],
                TextureConfig::default(),
                4096,
            )
            .is_err()
        );
    }

    #[test]
    fn excessive_data() {
        assert!(
            Texture2D::validate(
                2,
                2,
                TextureFormat::Rgba8,
                &[0; 20],
                TextureConfig::default(),
                4096,
            )
            .is_err()
        );
    }

    #[test]
    fn invalid_config() {
        let config = TextureConfig {
            generate_mipmaps: false,
            ..TextureConfig::default()
        };

        assert!(Texture2D::validate(2, 2, TextureFormat::Rgba8, &[0; 16], config, 4096,).is_err());
    }
}
