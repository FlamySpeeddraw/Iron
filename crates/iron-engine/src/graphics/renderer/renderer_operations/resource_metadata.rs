use crate::{ResourceHandle, ResourceMetadata};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn resource_metadata(&self, resource: ResourceHandle) -> Option<&ResourceMetadata> {
        match resource {
            ResourceHandle::VertexBuffer(id) => self.vertex_buffers.metadata(id),
            ResourceHandle::VertexArray(id) => self.vertex_arrays.metadata(id),
            ResourceHandle::UniformBuffer(id) => self.uniform_buffers.metadata(id),
            ResourceHandle::ShaderStorageBuffer(id) => self.shader_storage_buffers.metadata(id),
            ResourceHandle::InstanceBuffer(id) => self.instance_buffers.metadata(id),
            ResourceHandle::Mesh(id) => self.meshes.metadata(id),
            ResourceHandle::Shader(id) => self.shaders.metadata(id),
            ResourceHandle::ComputeShader(id) => self.compute_shaders.metadata(id),
            ResourceHandle::Texture(id) => self.textures.metadata(id),
            ResourceHandle::Cubemap(id) => self.cubemaps.metadata(id),
            ResourceHandle::Sampler(id) => self.samplers.metadata(id),
            ResourceHandle::Material(id) => self.materials.metadata(id),
            ResourceHandle::Model(id) => self.models.metadata(id),
            ResourceHandle::Framebuffer(id) => self.framebuffers.metadata(id),
            ResourceHandle::Renderbuffer(id) => self.renderbuffers.metadata(id),
        }
    }

    pub(crate) fn resource_metadata_mut(
        &mut self,
        resource: ResourceHandle,
    ) -> Option<&mut ResourceMetadata> {
        match resource {
            ResourceHandle::VertexBuffer(id) => self.vertex_buffers.metadata_mut(id),
            ResourceHandle::VertexArray(id) => self.vertex_arrays.metadata_mut(id),
            ResourceHandle::UniformBuffer(id) => self.uniform_buffers.metadata_mut(id),
            ResourceHandle::ShaderStorageBuffer(id) => self.shader_storage_buffers.metadata_mut(id),
            ResourceHandle::InstanceBuffer(id) => self.instance_buffers.metadata_mut(id),
            ResourceHandle::Mesh(id) => self.meshes.metadata_mut(id),
            ResourceHandle::Shader(id) => self.shaders.metadata_mut(id),
            ResourceHandle::ComputeShader(id) => self.compute_shaders.metadata_mut(id),
            ResourceHandle::Texture(id) => self.textures.metadata_mut(id),
            ResourceHandle::Cubemap(id) => self.cubemaps.metadata_mut(id),
            ResourceHandle::Sampler(id) => self.samplers.metadata_mut(id),
            ResourceHandle::Material(id) => self.materials.metadata_mut(id),
            ResourceHandle::Model(id) => self.models.metadata_mut(id),
            ResourceHandle::Framebuffer(id) => self.framebuffers.metadata_mut(id),
            ResourceHandle::Renderbuffer(id) => self.renderbuffers.metadata_mut(id),
        }
    }

    pub(crate) fn mark_resource_used(&mut self, resource: ResourceHandle) -> bool {
        self.resource_metadata_mut(resource)
            .is_some_and(ResourceMetadata::mark_used)
    }
}
