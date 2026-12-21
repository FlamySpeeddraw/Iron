use super::{
    GpuUploadHandle, SharedContextResult, gpu_native_resource::GpuNativeResource,
    gpu_upload_fence::GpuUploadFence,
};

pub(crate) struct GpuPendingUpload {
    handle: GpuUploadHandle,
    resource: GpuNativeResource,
    fence: GpuUploadFence,
    uploaded_bytes: usize,
}

impl GpuPendingUpload {
    pub(crate) fn new(
        gl: &glow::Context,
        handle: GpuUploadHandle,
        resource: GpuNativeResource,
        uploaded_bytes: usize,
    ) -> SharedContextResult<Self> {
        let fence = match GpuUploadFence::new(gl) {
            Ok(fence) => fence,

            Err(error) => {
                resource.destroy(gl);

                return Err(error);
            }
        };

        handle.synchronize();

        Ok(Self {
            handle,
            resource,
            fence,
            uploaded_bytes,
        })
    }

    pub(crate) fn handle(&self) -> &GpuUploadHandle {
        &self.handle
    }

    pub(crate) fn uploaded_bytes(&self) -> usize {
        self.uploaded_bytes
    }

    pub(crate) fn is_ready(&self, gl: &glow::Context) -> SharedContextResult<bool> {
        self.fence.poll(gl)
    }

    pub(crate) fn into_resource(self, gl: &glow::Context) -> GpuNativeResource {
        self.fence.destroy(gl);

        self.resource
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        self.fence.destroy(gl);
        self.resource.destroy(gl);
    }
}
