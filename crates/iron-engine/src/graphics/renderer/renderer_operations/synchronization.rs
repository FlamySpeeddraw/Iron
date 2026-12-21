use crate::EngineError;
use crate::{EngineResult, GpuFencePoint, GpuFenceStatus, GpuQueue, GpuSemaphore, ResourceBarrier};
impl super::super::Renderer {
    fn check_sync_support(&self) -> EngineResult<()> {
        if self.capabilities.version < crate::OpenGlVersion::new(3, 2) {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "GPU synchronization",
            });
        }
        Ok(())
    }
    pub(crate) fn signal_gpu_fence(&mut self) -> EngineResult<GpuFencePoint> {
        self.check_sync_support()?;
        let submission = self
            .deferred_resources
            .signal(&self.gl)
            .map_err(|_| EngineError::InvalidGraphicsResource)?;
        Ok(GpuFencePoint {
            owner: self.owner,
            submission,
        })
    }
    pub(crate) fn wait_gpu_fence(
        &mut self,
        point: GpuFencePoint,
        timeout_ns: u32,
    ) -> EngineResult<GpuFenceStatus> {
        if point.owner != self.owner || timeout_ns > i32::MAX as u32 {
            return Err(EngineError::InvalidGraphicsResource);
        }
        let status = self
            .deferred_resources
            .wait(&self.gl, point.submission, timeout_ns as i32);
        if status.is_signaled() {
            self.collect_deferred_resources()?
        }
        Ok(status)
    }
    pub(crate) fn signal_gpu_semaphore(&mut self) -> EngineResult<GpuSemaphore> {
        self.check_sync_support()?;
        let serial = self
            .semaphore_serial
            .checked_add(1)
            .ok_or(EngineError::InvalidGraphicsResource)?;
        let sync = crate::graphics::synchronization::NativeSemaphore::signal(&self.gl)?;
        self.semaphore_serial = serial;
        self.semaphores.insert(serial, sync);
        Ok(GpuSemaphore {
            owner: self.owner,
            serial,
        })
    }
    pub(crate) fn wait_gpu_semaphore(
        &mut self,
        token: GpuSemaphore,
        queue: GpuQueue,
    ) -> EngineResult<()> {
        if token.owner != self.owner {
            return Err(EngineError::InvalidGraphicsResource);
        }
        if queue == GpuQueue::Transfer && !self.asynchronous_uploads_enabled() {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "Transfer queue",
            });
        }
        let sync = self
            .semaphores
            .remove(&token.serial)
            .ok_or(EngineError::InvalidGraphicsResource)?;
        match queue {
            GpuQueue::Graphics => sync.wait(&self.gl),
            GpuQueue::Transfer => self
                .shared_gpu_context
                .as_ref()
                .unwrap()
                .enqueue_wait(sync)
                .map_err(|sync| {
                    self.semaphores.insert(token.serial, sync);
                    EngineError::InvalidGraphicsResource
                }),
        }
    }
    pub(crate) fn discard_gpu_semaphore(&mut self, token: GpuSemaphore) -> EngineResult<()> {
        if token.owner != self.owner {
            return Err(EngineError::InvalidGraphicsResource);
        }
        self.semaphores
            .remove(&token.serial)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .destroy(&self.gl);
        Ok(())
    }
    pub(crate) fn resource_barriers(&mut self, barriers: &[ResourceBarrier]) -> EngineResult<()> {
        crate::graphics::synchronization::apply_barriers(
            &self.gl,
            self.capabilities.version,
            barriers,
        )
    }
}
