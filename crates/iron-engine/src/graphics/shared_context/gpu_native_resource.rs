use glow::HasContext;

use super::GpuBufferUploadKind;

#[derive(Debug)]
pub(crate) enum GpuNativeResource {
    Buffer {
        handle: glow::NativeBuffer,
        kind: GpuBufferUploadKind,
        size: usize,
    },
    Texture2D {
        handle: glow::NativeTexture,
        width: u32,
        height: u32,
        mip_levels: u32,
    },
}

impl GpuNativeResource {
    pub(crate) fn estimated_bytes(&self) -> u64 {
        match self {
            Self::Buffer { size, .. } => *size as u64,

            Self::Texture2D {
                width,
                height,
                mip_levels,
                ..
            } => crate::graphics::resources::image_bytes(*width, *height, *mip_levels, 4),
        }
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            match self {
                Self::Buffer { handle, .. } => {
                    gl.delete_buffer(handle);
                }

                Self::Texture2D { handle, .. } => {
                    gl.delete_texture(handle);
                }
            }
        }
    }
}
