use crate::{CubemapId, MeshId, ShaderId, ShaderStorageBufferId, TextureId, UniformBufferId};

use super::ResourceHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeferredResource {
    Texture(TextureId),
    Cubemap(CubemapId),
    Mesh(MeshId),
    Shader(ShaderId),
    UniformBuffer(UniformBufferId),
    ShaderStorageBuffer(ShaderStorageBufferId),
}

impl DeferredResource {
    pub const fn handle(self) -> ResourceHandle {
        match self {
            Self::Texture(id) => ResourceHandle::Texture(id),
            Self::Cubemap(id) => ResourceHandle::Cubemap(id),
            Self::Mesh(id) => ResourceHandle::Mesh(id),
            Self::Shader(id) => ResourceHandle::Shader(id),
            Self::UniformBuffer(id) => ResourceHandle::UniformBuffer(id),
            Self::ShaderStorageBuffer(id) => ResourceHandle::ShaderStorageBuffer(id),
        }
    }
}
