use glow::HasContext;

use crate::{EngineError, EngineResult, graphics::resources::ResourceId};

use super::{CubemapFace, TextureConfig, TextureFormat};

pub enum CubemapResource {}

pub type CubemapId = ResourceId<CubemapResource>;

pub(crate) struct TextureCube {
    texture: glow::NativeTexture,
    size: u32,
    format: TextureFormat,
    config: TextureConfig,
}

impl TextureCube {
    pub(crate) fn new(
        gl: &glow::Context,
        size: u32,
        format: TextureFormat,
        faces: [&[u8]; 6],
        config: TextureConfig,
        max_size: u32,
    ) -> EngineResult<Self> {
        Self::validate(size, format, &faces, config, max_size)?;

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }

            let texture = gl.create_texture().map_err(EngineError::TextureCreation)?;

            let previous_texture = gl.get_parameter_texture(glow::TEXTURE_BINDING_CUBE_MAP);

            let previous_alignment = gl.get_parameter_i32(glow::UNPACK_ALIGNMENT);

            gl.bind_texture(glow::TEXTURE_CUBE_MAP, Some(texture));

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);

            for face in CubemapFace::ALL {
                gl.tex_image_2d(
                    face.to_gl(),
                    0,
                    format.internal_format(),
                    size as i32,
                    size as i32,
                    0,
                    format.pixel_format(),
                    format.pixel_type(),
                    glow::PixelUnpackData::Slice(Some(faces[face.index()])),
                );
            }

            gl.tex_parameter_i32(
                glow::TEXTURE_CUBE_MAP,
                glow::TEXTURE_MIN_FILTER,
                config.min_filter.to_gl(),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_CUBE_MAP,
                glow::TEXTURE_MAG_FILTER,
                config.mag_filter.to_gl(),
            );

            for parameter in [
                glow::TEXTURE_WRAP_S,
                glow::TEXTURE_WRAP_T,
                glow::TEXTURE_WRAP_R,
            ] {
                gl.tex_parameter_i32(
                    glow::TEXTURE_CUBE_MAP,
                    parameter,
                    glow::CLAMP_TO_EDGE as i32,
                );
            }

            if config.generate_mipmaps {
                gl.generate_mipmap(glow::TEXTURE_CUBE_MAP);
            }

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, previous_alignment);

            gl.bind_texture(glow::TEXTURE_CUBE_MAP, previous_texture);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_texture(texture);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self {
                texture,
                size,
                format,
                config,
            })
        }
    }

    fn validate(
        size: u32,
        format: TextureFormat,
        faces: &[&[u8]; 6],
        config: TextureConfig,
        max_size: u32,
    ) -> EngineResult<()> {
        if format.is_depth() {
            return Err(EngineError::InvalidTextureFormat);
        }

        if size == 0 || size > max_size || size > i32::MAX as u32 {
            return Err(EngineError::InvalidTextureDimensions {
                width: size,
                height: size,
            });
        }

        if !config.is_valid() {
            return Err(EngineError::InvalidTextureConfig);
        }

        let expected = format
            .upload_data_size(size, size)
            .ok_or(EngineError::TextureSizeOverflow)?;

        for face in CubemapFace::ALL {
            let received = faces[face.index()].len();

            if received != expected {
                return Err(EngineError::InvalidCubemapFaceData {
                    face,
                    expected,
                    received,
                });
            }
        }

        Ok(())
    }

    pub(crate) fn handle(&self) -> glow::NativeTexture {
        self.texture
    }

    pub(crate) fn mip_levels(&self) -> u32 {
        if self.config.generate_mipmaps {
            u32::BITS - self.size.leading_zeros()
        } else {
            1
        }
    }

    pub(crate) fn empty(
        gl: &glow::Context,
        size: u32,
        format: TextureFormat,
        config: TextureConfig,
        max_size: u32,
    ) -> EngineResult<Self> {
        if format.is_depth() {
            return Err(EngineError::InvalidTextureFormat);
        }

        if size == 0 || size > max_size || size > i32::MAX as u32 {
            return Err(EngineError::InvalidTextureDimensions {
                width: size,
                height: size,
            });
        }

        if !config.is_valid() {
            return Err(EngineError::InvalidTextureConfig);
        }

        let levels = if config.generate_mipmaps {
            u32::BITS - size.leading_zeros()
        } else {
            1
        };

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }

            let texture = gl.create_texture().map_err(EngineError::TextureCreation)?;

            let previous = gl.get_parameter_texture(glow::TEXTURE_BINDING_CUBE_MAP);

            gl.bind_texture(glow::TEXTURE_CUBE_MAP, Some(texture));

            gl.tex_storage_2d(
                glow::TEXTURE_CUBE_MAP,
                levels as i32,
                format.internal_format() as u32,
                size as i32,
                size as i32,
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_CUBE_MAP,
                glow::TEXTURE_MIN_FILTER,
                config.min_filter.to_gl(),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_CUBE_MAP,
                glow::TEXTURE_MAG_FILTER,
                config.mag_filter.to_gl(),
            );

            for parameter in [
                glow::TEXTURE_WRAP_S,
                glow::TEXTURE_WRAP_T,
                glow::TEXTURE_WRAP_R,
            ] {
                gl.tex_parameter_i32(
                    glow::TEXTURE_CUBE_MAP,
                    parameter,
                    glow::CLAMP_TO_EDGE as i32,
                );
            }

            gl.tex_parameter_i32(
                glow::TEXTURE_CUBE_MAP,
                glow::TEXTURE_MAX_LEVEL,
                levels as i32 - 1,
            );

            gl.bind_texture(glow::TEXTURE_CUBE_MAP, previous);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_texture(texture);

                return Err(EngineError::OpenGlError(error));
            }

            Ok(Self {
                texture,
                size,
                format,
                config,
            })
        }
    }

    pub(crate) fn size(&self) -> u32 {
        self.size
    }

    pub(crate) fn format(&self) -> TextureFormat {
        self.format
    }

    pub(crate) fn config(&self) -> TextureConfig {
        self.config
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_texture(glow::TEXTURE_CUBE_MAP, Some(self.texture));
        }
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.texture);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_cubemap() {
        let pixels = [255_u8; 16];

        assert!(
            TextureCube::validate(
                2,
                TextureFormat::Rgba8,
                &[pixels.as_slice(); 6],
                TextureConfig::cubemap(),
                4096,
            )
            .is_ok()
        );
    }

    #[test]
    fn reject_zero_size() {
        assert!(matches!(
            TextureCube::validate(
                0,
                TextureFormat::Rgba8,
                &[&[]; 6],
                TextureConfig::cubemap(),
                4096,
            ),
            Err(EngineError::InvalidTextureDimensions { .. }),
        ));
    }

    #[test]
    fn reject_oversized_cubemap() {
        assert!(matches!(
            TextureCube::validate(
                8192,
                TextureFormat::Rgba8,
                &[&[]; 6],
                TextureConfig::cubemap(),
                4096,
            ),
            Err(EngineError::InvalidTextureDimensions { .. }),
        ));
    }

    #[test]
    fn reject_invalid_face_data() {
        let pixels = [255_u8; 16];

        let mut faces = [pixels.as_slice(); 6];

        faces[CubemapFace::PositiveY.index()] = &[];

        assert!(matches!(
            TextureCube::validate(
                2,
                TextureFormat::Rgba8,
                &faces,
                TextureConfig::cubemap(),
                4096,
            ),
            Err(EngineError::InvalidCubemapFaceData {
                face: CubemapFace::PositiveY,
                ..
            }),
        ));
    }

    #[test]
    fn cubemap_face_indices() {
        for (index, face) in CubemapFace::ALL.into_iter().enumerate() {
            assert_eq!(face.index(), index);
        }
    }

    #[test]
    fn cubemap_face_targets() {
        for face in CubemapFace::ALL {
            assert_eq!(
                face.to_gl(),
                glow::TEXTURE_CUBE_MAP_POSITIVE_X + face.index() as u32,
            );
        }
    }

    #[test]
    fn valid_cubemap_config() {
        let config = TextureConfig::cubemap();

        assert!(config.is_valid());
        assert!(!config.generate_mipmaps);
    }

    #[test]
    fn valid_mipmap_config() {
        let config = TextureConfig::cubemap_mipmap();

        assert!(config.is_valid());
        assert!(config.generate_mipmaps);
    }
}
