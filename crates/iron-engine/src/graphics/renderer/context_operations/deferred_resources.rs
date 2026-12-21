use crate::{
    CubemapId, DeferredResource, EngineResult, GpuSubmissionStatistics, MeshId, ShaderId,
    ShaderStorageBufferId, TextureId, UniformBufferId,
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn defer_resource_destruction(&mut self, resource: DeferredResource) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.defer_resource_destruction(resource)
    }

    pub fn defer_delete_texture(&mut self, id: TextureId) -> EngineResult<()> {
        self.defer_resource_destruction(DeferredResource::Texture(id))
    }

    pub fn defer_delete_cubemap(&mut self, id: CubemapId) -> EngineResult<()> {
        self.defer_resource_destruction(DeferredResource::Cubemap(id))
    }

    pub fn defer_delete_mesh(&mut self, id: MeshId) -> EngineResult<()> {
        self.defer_resource_destruction(DeferredResource::Mesh(id))
    }

    pub fn defer_delete_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        self.defer_resource_destruction(DeferredResource::Shader(id))
    }

    pub fn defer_delete_uniform_buffer(&mut self, id: UniformBufferId) -> EngineResult<()> {
        self.defer_resource_destruction(DeferredResource::UniformBuffer(id))
    }

    pub fn defer_delete_shader_storage_buffer(
        &mut self,
        id: ShaderStorageBufferId,
    ) -> EngineResult<()> {
        self.defer_resource_destruction(DeferredResource::ShaderStorageBuffer(id))
    }

    pub fn is_resource_deferred(&self, resource: DeferredResource) -> bool {
        self.renderer.is_resource_deferred(resource)
    }

    pub fn collect_deferred_resources(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.collect_deferred_resources()
    }

    pub fn finish_deferred_resources(&mut self) {
        self.ensure_current();

        self.renderer.finish_deferred_resources();
    }

    pub fn gpu_submission_statistics(&self) -> GpuSubmissionStatistics {
        self.renderer.gpu_submission_statistics()
    }
}
