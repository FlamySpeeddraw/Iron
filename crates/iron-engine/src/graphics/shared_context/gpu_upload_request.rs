#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBufferUploadKind {
    Vertex,
    Index,
    Uniform,
    ShaderStorage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuUploadUsage {
    Static,
    Dynamic,
    Stream,
}

#[derive(Debug, Clone)]
pub enum GpuUploadRequest {
    Buffer {
        kind: GpuBufferUploadKind,
        usage: GpuUploadUsage,
        data: Vec<u8>,
    },
    TextureRgba8 {
        width: u32,
        height: u32,
        data: Vec<u8>,
        generate_mipmaps: bool,
    },
}

impl GpuUploadRequest {
    pub fn buffer(kind: GpuBufferUploadKind, usage: GpuUploadUsage, data: Vec<u8>) -> Self {
        Self::Buffer { kind, usage, data }
    }

    pub fn texture_rgba8(width: u32, height: u32, data: Vec<u8>, generate_mipmaps: bool) -> Self {
        Self::TextureRgba8 {
            width,
            height,
            data,
            generate_mipmaps,
        }
    }

    pub(crate) fn data(&self) -> &[u8] {
        match self {
            Self::Buffer { data, .. } | Self::TextureRgba8 { data, .. } => data,
        }
    }

    pub fn byte_count(&self) -> usize {
        self.data().len()
    }

    pub fn is_valid(&self) -> bool {
        match self {
            Self::Buffer { kind, data, .. } => {
                !data.is_empty()
                    && data.len() <= i32::MAX as usize
                    && match kind {
                        GpuBufferUploadKind::Index => data.len().is_multiple_of(4),
                        _ => true,
                    }
            }

            Self::TextureRgba8 {
                width,
                height,
                data,
                ..
            } => {
                if *width == 0
                    || *height == 0
                    || *width > i32::MAX as u32
                    || *height > i32::MAX as u32
                {
                    return false;
                }

                (*width as usize)
                    .checked_mul(*height as usize)
                    .and_then(|pixels| pixels.checked_mul(4))
                    == Some(data.len())
            }
        }
    }
}
