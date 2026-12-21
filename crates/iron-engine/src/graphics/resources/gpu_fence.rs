use glow::HasContext;

use super::GpuFenceStatus;

#[derive(Debug)]
pub(crate) struct GpuFence {
    handle: Option<glow::NativeFence>,
    submission: u64,
}

impl GpuFence {
    pub(crate) fn new(gl: &glow::Context, submission: u64) -> Result<Self, String> {
        let handle = unsafe { gl.fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE, 0)? };

        unsafe {
            gl.flush();
        }

        Ok(Self {
            handle: Some(handle),
            submission,
        })
    }

    pub(crate) fn submission(&self) -> u64 {
        self.submission
    }

    pub(crate) fn poll(&self, gl: &glow::Context) -> GpuFenceStatus {
        self.wait(gl, 0)
    }

    pub(crate) fn wait(&self, gl: &glow::Context, timeout_ns: i32) -> GpuFenceStatus {
        let Some(handle) = self.handle else {
            return GpuFenceStatus::Failed;
        };

        let result = unsafe { gl.client_wait_sync(handle, 0, timeout_ns.max(0)) };

        match result {
            glow::ALREADY_SIGNALED | glow::CONDITION_SATISFIED => GpuFenceStatus::Signaled,
            glow::TIMEOUT_EXPIRED => GpuFenceStatus::Pending,
            _ => GpuFenceStatus::Failed,
        }
    }

    pub(crate) fn destroy(&mut self, gl: &glow::Context) {
        if let Some(handle) = self.handle.take() {
            unsafe {
                gl.delete_sync(handle);
            }
        }
    }
}
