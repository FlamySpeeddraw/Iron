use crate::{DeferredResource, EngineError, EngineResult, GpuSubmissionStatistics};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn defer_resource_destruction(
        &mut self,
        resource: DeferredResource,
    ) -> EngineResult<()> {
        let handle = resource.handle();

        let metadata = self
            .resource_metadata(handle)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if metadata.status().is_pending_destruction() {
            return Ok(());
        }

        self.deferred_resources
            .retire(&self.gl, resource)
            .map_err(|error| {
                eprintln!("[GPU Synchronization] {error}");
                EngineError::InvalidGraphicsResource
            })?;

        if let Some(metadata) = self.resource_metadata_mut(handle) {
            metadata.mark_pending_destruction();
        }

        Ok(())
    }

    pub(crate) fn is_resource_deferred(&self, resource: DeferredResource) -> bool {
        self.deferred_resources.contains(resource)
    }

    fn destroy_deferred_resource(&mut self, resource: DeferredResource) -> EngineResult<()> {
        match resource {
            DeferredResource::Texture(id) => self.delete_texture(id),
            DeferredResource::Cubemap(id) => self.delete_cubemap(id),
            DeferredResource::Mesh(id) => self.delete_mesh(id),
            DeferredResource::Shader(id) => self.delete_shader(id),
            DeferredResource::UniformBuffer(id) => self.delete_uniform_buffer(id),
            DeferredResource::ShaderStorageBuffer(id) => self.delete_shader_storage_buffer(id),
        }
    }

    pub(crate) fn collect_deferred_resources(&mut self) -> EngineResult<()> {
        let resources = self.deferred_resources.collect(&self.gl).map_err(|error| {
            eprintln!("[GPU Synchronization] {error}");
            EngineError::InvalidGraphicsResource
        })?;

        for resource in resources {
            if let Err(error) = self.destroy_deferred_resource(resource) {
                if let Some(metadata) = self.resource_metadata_mut(resource.handle()) {
                    metadata.cancel_pending_destruction();
                }
                eprintln!("[Deferred Resources] {resource:?}: {error}");
            }
        }

        Ok(())
    }

    pub(crate) fn finish_deferred_resources(&mut self) {
        let resources = self.deferred_resources.finish(&self.gl);

        for resource in resources {
            if let Err(error) = self.destroy_deferred_resource(resource) {
                if let Some(metadata) = self.resource_metadata_mut(resource.handle()) {
                    metadata.cancel_pending_destruction();
                }
                eprintln!("[Deferred Resources] {resource:?}: {error}");
            }
        }
    }

    pub(crate) fn gpu_submission_statistics(&self) -> GpuSubmissionStatistics {
        GpuSubmissionStatistics {
            last_submission: self.deferred_resources.last_submission(),
            completed_submission: self.deferred_resources.completed_submission(),
            pending_fences: self.deferred_resources.pending_fences(),
            deferred_resources: self.deferred_resources.len(),
        }
    }
}
