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
        Self::allocate(
            gl,
            width,
            height,
            format,
            Some(data),
            config,
            max_texture_size,
        )
    }

    pub(crate) fn empty(
        gl: &glow::Context,
        width: u32,
        height: u32,
        format: TextureFormat,
        config: TextureConfig,
        max_texture_size: u32,
    ) -> EngineResult<Self> {
        if config.generate_mipmaps {
            return Err(EngineError::InvalidTextureConfig);
        }

        Self::allocate(gl, width, height, format, None, config, max_texture_size)
    }

    fn allocate(
        gl: &glow::Context,
        width: u32,
        height: u32,
        format: TextureFormat,
        data: Option<&[u8]>,
        config: TextureConfig,
        max_texture_size: u32,
    ) -> EngineResult<Self> {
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

        if format.is_depth() && config.generate_mipmaps {
            return Err(EngineError::InvalidTextureConfig);
        }

        let expected = format
            .upload_data_size(width, height)
            .ok_or(EngineError::TextureSizeOverflow)?;

        if let Some(data) = data
            && data.len() != expected
        {
            return Err(EngineError::InvalidTextureDataSize {
                expected,
                received: data.len(),
            });
        }

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }

            let texture = gl.create_texture().map_err(EngineError::TextureCreation)?;

            let previous_texture = gl.get_parameter_texture(glow::TEXTURE_BINDING_2D);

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
                format.pixel_type(),
                glow::PixelUnpackData::Slice(data),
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

            if format.is_depth() {
                gl.tex_parameter_i32(
                    glow::TEXTURE_2D,
                    glow::TEXTURE_COMPARE_MODE,
                    glow::NONE as i32,
                );
            }

            if config.generate_mipmaps {
                gl.generate_mipmap(glow::TEXTURE_2D);
            }

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, previous_alignment);

            gl.bind_texture(glow::TEXTURE_2D, previous_texture);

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

    pub(crate) fn handle(&self) -> glow::NativeTexture {
        self.texture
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

    pub(crate) fn from_native(
        texture: glow::NativeTexture,
        width: u32,
        height: u32,
        format: TextureFormat,
        config: TextureConfig,
    ) -> Self {
        Self {
            texture,
            width,
            height,
            format,
            config,
        }
    }
}
