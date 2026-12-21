use crate::{EngineResult, GpuFencePoint, GpuFenceStatus, GpuQueue, GpuSemaphore, ResourceBarrier};
impl super::super::RenderContext<'_> {
    pub fn poll_gpu_fence(&mut self, point: GpuFencePoint) -> EngineResult<GpuFenceStatus> {
        self.wait_gpu_fence(point, 0)
    }
    pub fn signal_gpu_fence(&mut self) -> EngineResult<GpuFencePoint> {
        self.ensure_current();
        self.renderer.signal_gpu_fence()
    }
    pub fn wait_gpu_fence(
        &mut self,
        point: GpuFencePoint,
        timeout_ns: u32,
    ) -> EngineResult<GpuFenceStatus> {
        self.ensure_current();
        self.renderer.wait_gpu_fence(point, timeout_ns)
    }
    pub fn signal_gpu_semaphore(&mut self) -> EngineResult<GpuSemaphore> {
        self.ensure_current();
        self.renderer.signal_gpu_semaphore()
    }
    pub fn wait_gpu_semaphore(&mut self, token: GpuSemaphore, queue: GpuQueue) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.wait_gpu_semaphore(token, queue)
    }
    pub fn discard_gpu_semaphore(&mut self, token: GpuSemaphore) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.discard_gpu_semaphore(token)
    }
    pub fn resource_barriers(&mut self, barriers: &[ResourceBarrier]) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.resource_barriers(barriers)
    }
}
