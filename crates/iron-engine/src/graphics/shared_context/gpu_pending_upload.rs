use super::{
    SharedContextError, SharedContextResult,
    gpu_resource_transfer::{GpuResourceTransfer, GpuResourceTransferSender},
    gpu_upload_fence::GpuUploadFence,
};
use std::time::Instant;
pub(super) struct GpuPendingUpload {
    transfers: Vec<GpuResourceTransfer>,
    start: Option<Instant>,
    fence: GpuUploadFence,
}
impl GpuPendingUpload {
    pub fn new(
        gl: &glow::Context,
        transfers: Vec<GpuResourceTransfer>,
        start: Option<Instant>,
    ) -> SharedContextResult<Self> {
        match GpuUploadFence::new(gl) {
            Ok(fence) => Ok(Self {
                transfers,
                start,
                fence,
            }),
            Err(error) => {
                Self::discard(gl, transfers, &error);
                Err(error)
            }
        }
    }
    pub fn ready(&self, gl: &glow::Context, wait: bool) -> SharedContextResult<bool> {
        if wait {
            self.fence.wait(gl, 1_000_000)
        } else {
            self.fence.poll(gl)
        }
    }
    pub fn complete(self, gl: &glow::Context, sender: &GpuResourceTransferSender) {
        self.fence.destroy(gl);
        let timing = self.start.map(|start| {
            let bytes = self
                .transfers
                .iter()
                .filter(|t| t.handle.measure_transfer)
                .map(|t| t.uploaded_bytes)
                .sum::<usize>();
            (start.elapsed(), bytes)
        });
        for mut transfer in self.transfers {
            if transfer.handle.measure_transfer
                && let Some((elapsed, total)) = timing
            {
                transfer.elapsed =
                    Some(elapsed.mul_f64(transfer.uploaded_bytes as f64 / total as f64));
            }
            if let Err(transfer) = sender.send(transfer) {
                transfer.resource.destroy(gl);
                transfer
                    .handle
                    .complete(Err(SharedContextError::WorkerClosed));
            }
        }
    }
    pub fn cancel(self, gl: &glow::Context, error: &SharedContextError) {
        self.fence.destroy(gl);
        Self::discard(gl, self.transfers, error);
    }
    fn discard(
        gl: &glow::Context,
        transfers: Vec<GpuResourceTransfer>,
        error: &SharedContextError,
    ) {
        for transfer in transfers {
            transfer.resource.destroy(gl);
            transfer.handle.complete(Err(error.clone()));
        }
    }
}
