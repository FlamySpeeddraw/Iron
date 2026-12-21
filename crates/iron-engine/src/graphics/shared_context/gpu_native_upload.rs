use glow::HasContext;

use super::{
    GpuBufferUploadKind, GpuUploadRequest, GpuUploadUsage, SharedContextError, SharedContextResult,
    gpu_native_resource::GpuNativeResource,
};

pub(crate) struct GpuNativeUpload;

impl GpuNativeUpload {
    pub(crate) fn execute(
        gl: &glow::Context,
        request: GpuUploadRequest,
    ) -> SharedContextResult<GpuNativeResource> {
        if !request.is_valid() {
            return Err(SharedContextError::InvalidUploadData);
        }

        Self::check_error(gl)?;

        match request {
            GpuUploadRequest::Buffer { kind, usage, data } => {
                Self::upload_buffer(gl, kind, usage, &data)
            }

            GpuUploadRequest::TextureRgba8 {
                width,
                height,
                data,
                generate_mipmaps,
            } => Self::upload_texture(gl, width, height, &data, generate_mipmaps),
        }
    }

    fn upload_buffer(
        gl: &glow::Context,
        kind: GpuBufferUploadKind,
        usage: GpuUploadUsage,
        data: &[u8],
    ) -> SharedContextResult<GpuNativeResource> {
        let handle =
            unsafe { gl.create_buffer() }.map_err(SharedContextError::ResourceCreationFailed)?;

        let gl_usage = match usage {
            GpuUploadUsage::Static => glow::STATIC_DRAW,
            GpuUploadUsage::Dynamic => glow::DYNAMIC_DRAW,
            GpuUploadUsage::Stream => glow::STREAM_DRAW,
        };

        unsafe {
            gl.bind_buffer(glow::COPY_WRITE_BUFFER, Some(handle));

            gl.buffer_data_u8_slice(glow::COPY_WRITE_BUFFER, data, gl_usage);

            gl.bind_buffer(glow::COPY_WRITE_BUFFER, None);
        }

        if let Err(error) = Self::check_error(gl) {
            unsafe {
                gl.delete_buffer(handle);
            }

            return Err(error);
        }

        Ok(GpuNativeResource::Buffer {
            handle,
            kind,
            size: data.len(),
        })
    }

    fn upload_texture(
        gl: &glow::Context,
        width: u32,
        height: u32,
        data: &[u8],
        generate_mipmaps: bool,
    ) -> SharedContextResult<GpuNativeResource> {
        let handle =
            unsafe { gl.create_texture() }.map_err(SharedContextError::ResourceCreationFailed)?;

        let mip_levels = if generate_mipmaps {
            width.max(height).ilog2() + 1
        } else {
            1
        };

        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(handle));

            gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER, None);

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);

            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                width as i32,
                height as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(data)),
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                if generate_mipmaps {
                    glow::LINEAR_MIPMAP_LINEAR as i32
                } else {
                    glow::LINEAR as i32
                },
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );

            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);

            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::REPEAT as i32);

            if generate_mipmaps {
                gl.generate_mipmap(glow::TEXTURE_2D);
            }

            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);

            gl.bind_texture(glow::TEXTURE_2D, None);
        }

        if let Err(error) = Self::check_error(gl) {
            unsafe {
                gl.delete_texture(handle);
            }

            return Err(error);
        }

        Ok(GpuNativeResource::Texture2D {
            handle,
            width,
            height,
            mip_levels,
        })
    }

    fn check_error(gl: &glow::Context) -> SharedContextResult<()> {
        let error = unsafe { gl.get_error() };

        if error == glow::NO_ERROR {
            Ok(())
        } else {
            Err(SharedContextError::ResourceCreationFailed(format!(
                "OpenGL error: 0x{error:04X}"
            )))
        }
    }
}
