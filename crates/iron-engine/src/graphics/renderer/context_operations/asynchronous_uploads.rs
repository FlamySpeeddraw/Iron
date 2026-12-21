use crate::{
    GpuBufferUploadKind, GpuUploadHandle, GpuUploadRequest, GpuUploadUsage, ShaderStorageBufferId,
    SharedContextError, SharedContextResult, TextureId, UniformBufferId, VertexBufferId,
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn asynchronous_uploads_enabled(&self) -> bool {
        self.renderer.asynchronous_uploads_enabled()
    }

    pub fn pending_gpu_uploads(&self) -> usize {
        self.renderer.pending_gpu_uploads()
    }

    pub fn pending_gpu_upload_bytes(&self) -> usize {
        self.renderer.pending_gpu_upload_bytes()
    }

    pub fn submit_gpu_upload(
        &mut self,
        request: GpuUploadRequest,
    ) -> SharedContextResult<GpuUploadHandle> {
        self.ensure_current();

        self.renderer.submit_gpu_upload(request)
    }

    pub fn gpu_transfer_statistics(&self) -> Option<crate::GpuTransferStatistics> {
        self.renderer.gpu_transfer_statistics()
    }

    pub fn submit_gpu_upload_batch(
        &mut self,
        batch: crate::GpuUploadBatch,
    ) -> SharedContextResult<Vec<GpuUploadHandle>> {
        self.ensure_current();
        self.renderer.submit_gpu_upload_batch(batch)
    }

    pub fn collect_gpu_uploads(&mut self) -> usize {
        self.ensure_current();

        self.renderer.collect_gpu_uploads()
    }

    pub fn upload_texture_async(
        &mut self,
        width: u32,
        height: u32,
        data: Vec<u8>,
        generate_mipmaps: bool,
    ) -> SharedContextResult<GpuUploadHandle> {
        self.submit_gpu_upload(GpuUploadRequest::texture_rgba8(
            width,
            height,
            data,
            generate_mipmaps,
        ))
    }

    pub fn upload_vertex_buffer_async(
        &mut self,
        data: Vec<f32>,
        usage: GpuUploadUsage,
    ) -> SharedContextResult<GpuUploadHandle> {
        let bytes = data.into_iter().flat_map(f32::to_ne_bytes).collect();

        self.submit_gpu_upload(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Vertex,
            usage,
            bytes,
        ))
    }

    pub fn upload_uniform_buffer_async(
        &mut self,
        data: Vec<u8>,
        usage: GpuUploadUsage,
    ) -> SharedContextResult<GpuUploadHandle> {
        self.submit_gpu_upload(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Uniform,
            usage,
            data,
        ))
    }

    pub fn upload_shader_storage_buffer_async(
        &mut self,
        data: Vec<u8>,
        usage: GpuUploadUsage,
    ) -> SharedContextResult<GpuUploadHandle> {
        self.submit_gpu_upload(GpuUploadRequest::buffer(
            GpuBufferUploadKind::ShaderStorage,
            usage,
            data,
        ))
    }

    pub fn poll_texture_upload(
        &mut self,
        handle: &GpuUploadHandle,
    ) -> SharedContextResult<Option<TextureId>> {
        self.collect_gpu_uploads();

        handle.texture()
    }

    pub fn poll_vertex_buffer_upload(
        &mut self,
        handle: &GpuUploadHandle,
    ) -> SharedContextResult<Option<VertexBufferId>> {
        self.collect_gpu_uploads();

        match handle.resource()? {
            Some(crate::GpuUploadedResource::VertexBuffer(id)) => Ok(Some(id)),

            Some(_) => Err(SharedContextError::InvalidUploadData),

            None => Ok(None),
        }
    }

    pub fn poll_uniform_buffer_upload(
        &mut self,
        handle: &GpuUploadHandle,
    ) -> SharedContextResult<Option<UniformBufferId>> {
        self.collect_gpu_uploads();

        match handle.resource()? {
            Some(crate::GpuUploadedResource::UniformBuffer(id)) => Ok(Some(id)),

            Some(_) => Err(SharedContextError::InvalidUploadData),

            None => Ok(None),
        }
    }

    pub fn poll_shader_storage_buffer_upload(
        &mut self,
        handle: &GpuUploadHandle,
    ) -> SharedContextResult<Option<ShaderStorageBufferId>> {
        self.collect_gpu_uploads();

        match handle.resource()? {
            Some(crate::GpuUploadedResource::ShaderStorageBuffer(id)) => Ok(Some(id)),

            Some(_) => Err(SharedContextError::InvalidUploadData),

            None => Ok(None),
        }
    }
}
