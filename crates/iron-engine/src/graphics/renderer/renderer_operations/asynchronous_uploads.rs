use crate::{
    GpuBufferUploadKind, GpuUploadHandle, GpuUploadRequest, GpuUploadResult, SharedContextError,
    SharedContextResult,
    graphics::{resources::image_bytes, shared_context::SharedGpuContext},
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn set_shared_gpu_context(&mut self, context: SharedGpuContext) {
        self.shutdown_shared_gpu_context();

        self.shared_gpu_context = Some(context);
    }

    pub(crate) fn shutdown_shared_gpu_context(&mut self) {
        if let Some(mut context) = self.shared_gpu_context.take() {
            context.shutdown(&self.gl);
            self.upload_reservations.clear();
        }
    }

    pub(crate) fn asynchronous_uploads_enabled(&self) -> bool {
        self.shared_gpu_context
            .as_ref()
            .is_some_and(SharedGpuContext::is_running)
    }

    pub(crate) fn pending_gpu_uploads(&self) -> usize {
        self.shared_gpu_context
            .as_ref()
            .map_or(0, SharedGpuContext::pending_uploads)
    }

    pub(crate) fn pending_gpu_upload_bytes(&self) -> usize {
        self.shared_gpu_context
            .as_ref()
            .map_or(0, SharedGpuContext::pending_bytes)
    }

    pub(crate) fn submit_gpu_upload(
        &mut self,
        request: GpuUploadRequest,
    ) -> SharedContextResult<GpuUploadHandle> {
        let context = self
            .shared_gpu_context
            .as_ref()
            .ok_or(SharedContextError::WorkerClosed)?;

        if !request.is_valid() {
            return Err(SharedContextError::InvalidUploadData);
        }

        let estimated_bytes = self.validate_gpu_upload_request(&request)?;

        self.validate_resource_allocation(estimated_bytes)
            .map_err(|error| SharedContextError::ResourceCreationFailed(error.to_string()))?;

        let handle = context.submit(request, self.profiler.measures_resources())?;
        self.upload_reservations
            .insert(handle.id(), (handle.clone(), estimated_bytes));
        Ok(handle)
    }

    pub(crate) fn gpu_transfer_statistics(&self) -> Option<crate::GpuTransferStatistics> {
        self.shared_gpu_context
            .as_ref()
            .map(SharedGpuContext::statistics)
    }

    pub(crate) fn submit_gpu_upload_batch(
        &mut self,
        batch: crate::GpuUploadBatch,
    ) -> SharedContextResult<Vec<GpuUploadHandle>> {
        let context = self
            .shared_gpu_context
            .as_ref()
            .ok_or(SharedContextError::WorkerClosed)?;
        let mut sizes = Vec::with_capacity(batch.commands().len());
        let mut total = 0u64;
        for request in batch.commands() {
            if !request.is_valid() {
                return Err(SharedContextError::InvalidUploadData);
            }
            let size = self.validate_gpu_upload_request(request)?;
            total = total
                .checked_add(size)
                .ok_or(SharedContextError::InvalidUploadData)?;
            sizes.push(size);
        }
        self.validate_resource_allocation(total)
            .map_err(|error| SharedContextError::ResourceCreationFailed(error.to_string()))?;
        let handles = context.submit_batch(batch, self.profiler.measures_resources())?;
        for (handle, size) in handles.iter().zip(sizes) {
            self.upload_reservations
                .insert(handle.id(), (handle.clone(), size));
        }
        Ok(handles)
    }

    fn validate_gpu_upload_request(&self, request: &GpuUploadRequest) -> SharedContextResult<u64> {
        match request {
            GpuUploadRequest::Buffer { kind, data, .. } => {
                let size = data.len();

                let valid = match kind {
                    GpuBufferUploadKind::Vertex => size.is_multiple_of(4),

                    GpuBufferUploadKind::Index => false,

                    GpuBufferUploadKind::Uniform => {
                        self.capabilities.supports_ubo
                            && size <= self.capabilities.max_uniform_block_size
                    }

                    GpuBufferUploadKind::ShaderStorage => {
                        self.capabilities.supports_ssbo
                            && size <= self.capabilities.max_shader_storage_block_size
                    }
                };

                if !valid {
                    return Err(SharedContextError::InvalidUploadData);
                }

                Ok(size as u64)
            }

            GpuUploadRequest::TextureRgba8 {
                width,
                height,
                generate_mipmaps,
                ..
            } => {
                if *width > self.capabilities.max_texture_size
                    || *height > self.capabilities.max_texture_size
                {
                    return Err(SharedContextError::InvalidUploadData);
                }

                let levels = if *generate_mipmaps {
                    (*width).max(*height).ilog2() + 1
                } else {
                    1
                };

                Ok(image_bytes(*width, *height, levels, 4))
            }
        }
    }

    pub(crate) fn collect_gpu_uploads(&mut self) -> usize {
        let mut collected = 0;

        while let Some(context) = self.shared_gpu_context.as_ref() {
            let transfer = match context.receive() {
                Ok(Some(transfer)) => transfer,
                Ok(None) | Err(_) => break,
            };

            let handle = transfer.handle;
            self.upload_reservations.remove(&handle.id());

            let result = self
                .adopt_native_resource(transfer.resource)
                .map(|resource| GpuUploadResult {
                    id: handle.id(),
                    kind: resource.kind(),
                    uploaded_bytes: transfer.uploaded_bytes,
                    resource: Some(resource),
                });

            if result.is_ok()
                && let Some(elapsed) = transfer.elapsed
                && let Some(metrics) = self.profiler.resource_metrics()
            {
                metrics.record_async_transfer(transfer.uploaded_bytes as u64, elapsed);
            }
            handle.complete(result);

            collected += 1;
        }

        self.upload_reservations
            .retain(|_, (handle, _)| !handle.is_finished());
        collected
    }
}
