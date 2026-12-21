use crate::{
    ComputeShaderId, CubemapId, FramebufferId, InstanceBufferId, MaterialId, MeshId, ModelId,
    RenderbufferId, SamplerId, ShaderId, ShaderStorageBufferId, TextureId, UniformBufferId,
    VertexArrayId, VertexBufferId,
};

use super::ResourceKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceHandle {
    VertexBuffer(VertexBufferId),
    VertexArray(VertexArrayId),
    UniformBuffer(UniformBufferId),
    ShaderStorageBuffer(ShaderStorageBufferId),
    InstanceBuffer(InstanceBufferId),
    Mesh(MeshId),
    Shader(ShaderId),
    ComputeShader(ComputeShaderId),
    Texture(TextureId),
    Cubemap(CubemapId),
    Sampler(SamplerId),
    Material(MaterialId),
    Model(ModelId),
    Framebuffer(FramebufferId),
    Renderbuffer(RenderbufferId),
}

impl ResourceHandle {
    pub const fn kind(self) -> ResourceKind {
        match self {
            Self::VertexBuffer(_) => ResourceKind::VertexBuffer,
            Self::VertexArray(_) => ResourceKind::VertexArray,
            Self::UniformBuffer(_) => ResourceKind::UniformBuffer,
            Self::ShaderStorageBuffer(_) => ResourceKind::ShaderStorageBuffer,
            Self::InstanceBuffer(_) => ResourceKind::InstanceBuffer,
            Self::Mesh(_) => ResourceKind::Mesh,
            Self::Shader(_) => ResourceKind::Shader,
            Self::ComputeShader(_) => ResourceKind::ComputeShader,
            Self::Texture(_) => ResourceKind::Texture,
            Self::Cubemap(_) => ResourceKind::Cubemap,
            Self::Sampler(_) => ResourceKind::Sampler,
            Self::Material(_) => ResourceKind::Material,
            Self::Model(_) => ResourceKind::Model,
            Self::Framebuffer(_) => ResourceKind::Framebuffer,
            Self::Renderbuffer(_) => ResourceKind::Renderbuffer,
        }
    }
}
