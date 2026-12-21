use glow::HasContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct OpenGlVersion {
    pub major: u32,
    pub minor: u32,
}

impl OpenGlVersion {
    pub const V3_3: Self = Self::new(3, 3);

    pub const V4_0: Self = Self::new(4, 0);
    pub const V4_1: Self = Self::new(4, 1);
    pub const V4_2: Self = Self::new(4, 2);
    pub const V4_3: Self = Self::new(4, 3);
    pub const V4_4: Self = Self::new(4, 4);
    pub const V4_5: Self = Self::new(4, 5);
    pub const V4_6: Self = Self::new(4, 6);

    pub const MINIMUM: Self = Self::V3_3;
    pub const DEFAULT: Self = Self::V4_3;
    pub const LATEST: Self = Self::V4_6;

    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}

#[derive(Debug, Clone)]
pub struct GraphicsCapabilities {
    pub version: OpenGlVersion,
    pub vendor: String,
    pub renderer: String,
    pub shading_language_version: String,
    pub supports_ubo: bool,
    pub supports_ssbo: bool,
    pub uniform_buffer_offset_alignment: usize,
    pub shader_storage_buffer_offset_alignment: usize,
    pub max_uniform_block_size: usize,
    pub max_uniform_buffer_bindings: u32,
    pub max_shader_storage_block_size: usize,
    pub max_shader_storage_buffer_bindings: u32,
    pub max_texture_size: u32,
    pub max_combined_texture_image_units: u32,
    pub max_fragment_texture_image_units: u32,
    pub max_cubemap_size: u32,
    pub max_renderbuffer_size: u32,
    pub max_color_attachments: u32,
    pub max_draw_buffers: u32,
    pub max_viewport_width: i32,
    pub max_viewport_height: i32,
}

impl GraphicsCapabilities {
    pub(crate) fn detect(gl: &glow::Context) -> Self {
        unsafe {
            let version = OpenGlVersion::new(
                gl.get_parameter_i32(glow::MAJOR_VERSION) as u32,
                gl.get_parameter_i32(glow::MINOR_VERSION) as u32,
            );
            let extensions = gl.supported_extensions();
            let supports_ubo = version >= OpenGlVersion::new(3, 1)
                || extensions.contains("GL_ARB_uniform_buffer_object");
            let supports_ssbo = version >= OpenGlVersion::V4_3
                || extensions.contains("GL_ARB_shader_storage_buffer_object");

            let max_uniform_block_size = if supports_ubo {
                gl.get_parameter_i32(glow::MAX_UNIFORM_BLOCK_SIZE).max(0) as usize
            } else {
                0
            };

            let max_uniform_buffer_bindings = if supports_ubo {
                gl.get_parameter_i32(glow::MAX_UNIFORM_BUFFER_BINDINGS)
                    .max(0) as u32
            } else {
                0
            };

            let max_shader_storage_block_size = if supports_ssbo {
                gl.get_parameter_i64(glow::MAX_SHADER_STORAGE_BLOCK_SIZE)
                    .max(0) as usize
            } else {
                0
            };

            let max_shader_storage_buffer_bindings = if supports_ssbo {
                gl.get_parameter_i32(glow::MAX_SHADER_STORAGE_BUFFER_BINDINGS)
                    .max(0) as u32
            } else {
                0
            };

            let max_cubemap_size =
                gl.get_parameter_i32(glow::MAX_CUBE_MAP_TEXTURE_SIZE).max(0) as u32;

            let max_renderbuffer_size =
                gl.get_parameter_i32(glow::MAX_RENDERBUFFER_SIZE).max(0) as u32;

            let max_color_attachments =
                gl.get_parameter_i32(glow::MAX_COLOR_ATTACHMENTS).max(0) as u32;

            let max_draw_buffers = gl.get_parameter_i32(glow::MAX_DRAW_BUFFERS).max(0) as u32;

            let mut max_viewport_dimensions = [0i32; 2];

            gl.get_parameter_i32_slice(glow::MAX_VIEWPORT_DIMS, &mut max_viewport_dimensions);

            Self {
                version,
                vendor: gl.get_parameter_string(glow::VENDOR),
                renderer: gl.get_parameter_string(glow::RENDERER),
                shading_language_version: gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION),
                supports_ubo,
                supports_ssbo,
                uniform_buffer_offset_alignment: if supports_ubo {
                    gl.get_parameter_i32(glow::UNIFORM_BUFFER_OFFSET_ALIGNMENT)
                        .max(0) as usize
                } else {
                    0
                },
                shader_storage_buffer_offset_alignment: if supports_ssbo {
                    gl.get_parameter_i32(glow::SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT)
                        .max(0) as usize
                } else {
                    0
                },
                max_uniform_block_size,
                max_uniform_buffer_bindings,
                max_shader_storage_block_size,
                max_shader_storage_buffer_bindings,
                max_texture_size: gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(0) as u32,
                max_combined_texture_image_units: gl
                    .get_parameter_i32(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS)
                    .max(0) as u32,
                max_fragment_texture_image_units: gl
                    .get_parameter_i32(glow::MAX_TEXTURE_IMAGE_UNITS)
                    .max(0) as u32,
                max_cubemap_size,
                max_renderbuffer_size,
                max_color_attachments,
                max_draw_buffers,
                max_viewport_width: max_viewport_dimensions[0],
                max_viewport_height: max_viewport_dimensions[1],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_major_versions() {
        assert!(OpenGlVersion::V4_3 > OpenGlVersion::V3_3);
    }

    #[test]
    fn compare_minor_versions() {
        assert!(OpenGlVersion::V4_6 > OpenGlVersion::V4_3);
    }

    #[test]
    fn equal_versions() {
        assert_eq!(OpenGlVersion::new(4, 3), OpenGlVersion::V4_3);
    }
}
