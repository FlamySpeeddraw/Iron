use glow::HasContext;

use super::{SharedContextError, SharedContextResult};

#[derive(Debug)]
pub(crate) struct GpuUploadFence {
    handle: glow::NativeFence,
}

impl GpuUploadFence {
    pub(crate) fn new(gl: &glow::Context) -> SharedContextResult<Self> {
        let handle = unsafe { gl.fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE, 0) }
            .map_err(SharedContextError::SynchronizationFailed)?;

        unsafe {
            gl.flush();
        }

        Ok(Self { handle })
    }

    pub(crate) fn poll(&self, gl: &glow::Context) -> SharedContextResult<bool> {
        self.wait(gl, 0)
    }

    pub(crate) fn wait(&self, gl: &glow::Context, timeout_ns: i32) -> SharedContextResult<bool> {
        let status = unsafe { gl.client_wait_sync(self.handle, 0, timeout_ns.max(0)) };

        match status {
            glow::ALREADY_SIGNALED | glow::CONDITION_SATISFIED => Ok(true),

            glow::TIMEOUT_EXPIRED => Ok(false),

            _ => Err(SharedContextError::SynchronizationFailed(format!(
                "Invalid fence status: 0x{status:04X}"
            ))),
        }
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_sync(self.handle);
        }
    }
}
