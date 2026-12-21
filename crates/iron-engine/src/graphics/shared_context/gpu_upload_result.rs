use crate::{ShaderStorageBufferId, TextureId, UniformBufferId, VertexBufferId};

use super::GpuBufferUploadKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuUploadId(pub(crate) u64);

impl GpuUploadId {
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuUploadStatus {
    Pending,
    Uploading,
    Synchronizing,
    Ready,
    Failed,
    Cancelled,
}

impl GpuUploadStatus {
    pub const fn is_finished(self) -> bool {
        matches!(self, Self::Ready | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuUploadedResourceKind {
    Buffer(GpuBufferUploadKind),
    Texture2D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuUploadedResource {
    Texture(TextureId),
    VertexBuffer(VertexBufferId),
    UniformBuffer(UniformBufferId),
    ShaderStorageBuffer(ShaderStorageBufferId),
}

impl GpuUploadedResource {
    pub const fn kind(self) -> GpuUploadedResourceKind {
        match self {
            Self::Texture(_) => GpuUploadedResourceKind::Texture2D,

            Self::VertexBuffer(_) => GpuUploadedResourceKind::Buffer(GpuBufferUploadKind::Vertex),

            Self::UniformBuffer(_) => GpuUploadedResourceKind::Buffer(GpuBufferUploadKind::Uniform),

            Self::ShaderStorageBuffer(_) => {
                GpuUploadedResourceKind::Buffer(GpuBufferUploadKind::ShaderStorage)
            }
        }
    }

    pub const fn texture(self) -> Option<TextureId> {
        match self {
            Self::Texture(id) => Some(id),
            _ => None,
        }
    }

    pub const fn vertex_buffer(self) -> Option<VertexBufferId> {
        match self {
            Self::VertexBuffer(id) => Some(id),
            _ => None,
        }
    }

    pub const fn uniform_buffer(self) -> Option<UniformBufferId> {
        match self {
            Self::UniformBuffer(id) => Some(id),
            _ => None,
        }
    }

    pub const fn shader_storage_buffer(self) -> Option<ShaderStorageBufferId> {
        match self {
            Self::ShaderStorageBuffer(id) => Some(id),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuUploadResult {
    pub id: GpuUploadId,
    pub kind: GpuUploadedResourceKind,
    pub uploaded_bytes: usize,
    pub resource: Option<GpuUploadedResource>,
}
