use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, mpsc},
    thread::{self, JoinHandle},
};

use glfw::{Context, PWindow};

use super::{
    GpuNativeWorker, GpuResourceTransferReceiver, GpuUploadHandle, GpuUploadQueue,
    GpuUploadRequest, SharedContextError, SharedContextResult,
    gpu_resource_transfer::GpuResourceTransfer, gpu_resource_transfer_channel,
};

pub(crate) struct SharedGpuContext {
    window: PWindow,
    queue: Arc<GpuUploadQueue>,
    receiver: GpuResourceTransferReceiver,
    worker: Option<JoinHandle<()>>,
}

impl SharedGpuContext {
    pub(crate) fn new(mut window: PWindow) -> SharedContextResult<Self> {
        let queue = Arc::new(GpuUploadQueue::new());

        let worker_queue = Arc::clone(&queue);

        let (sender, receiver) = gpu_resource_transfer_channel();

        let (startup_sender, startup_receiver) = mpsc::sync_channel(1);

        let mut context = window.render_context();

        let worker = thread::Builder::new()
            .name("iron-shared-opengl".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    context.make_current();

                    if !context.is_current() {
                        let _ =
                            startup_sender.send(Err(SharedContextError::ContextActivationFailed));

                        return;
                    }

                    let gl = unsafe {
                        glow::Context::from_loader_function(|name| {
                            context
                                .get_proc_address(name)
                                .map_or(std::ptr::null(), |ptr| ptr as *const std::ffi::c_void)
                        })
                    };

                    let pool = match super::staging_pool::StagingPool::new(&gl) {
                        Ok(pool) => pool,
                        Err(error) => {
                            let _ = startup_sender.send(Err(error));
                            return;
                        }
                    };
                    worker_queue.publish(pool.statistics());
                    if startup_sender.send(Ok(())).is_err() {
                        return;
                    }

                    GpuNativeWorker::run(&pool, &worker_queue, &sender);
                }));

                worker_queue.close();

                glfw::make_context_current(None);

                if result.is_err() {
                    eprintln!("[GPU Worker] Worker panicked");
                }
            })
            .map_err(|_| SharedContextError::WorkerCreationFailed)?;

        match startup_receiver.recv() {
            Ok(Ok(())) => {}

            Ok(Err(error)) => {
                queue.close();

                let _ = worker.join();

                return Err(error);
            }

            Err(_) => {
                queue.close();

                let _ = worker.join();

                return Err(SharedContextError::WorkerPanicked);
            }
        }

        Ok(Self {
            window,
            queue,
            receiver,
            worker: Some(worker),
        })
    }

    pub(crate) fn submit(
        &self,
        request: GpuUploadRequest,
        measure_transfer: bool,
    ) -> SharedContextResult<GpuUploadHandle> {
        self.queue.submit_measured(request, measure_transfer)
    }

    pub(crate) fn submit_batch(
        &self,
        batch: super::GpuUploadBatch,
        measure_transfer: bool,
    ) -> SharedContextResult<Vec<GpuUploadHandle>> {
        self.queue.submit_batch_measured(batch, measure_transfer)
    }

    pub(crate) fn statistics(&self) -> super::GpuTransferStatistics {
        self.queue.statistics()
    }

    pub(crate) fn receive(&self) -> SharedContextResult<Option<GpuResourceTransfer>> {
        self.receiver.receive()
    }

    pub(crate) fn is_running(&self) -> bool {
        !self.queue.is_closed()
            && self
                .worker
                .as_ref()
                .is_some_and(|worker| !worker.is_finished())
    }

    pub(crate) fn pending_uploads(&self) -> usize {
        self.queue.len()
    }

    pub(crate) fn pending_bytes(&self) -> usize {
        self.queue.pending_bytes()
    }

    pub(crate) fn enqueue_wait(
        &self,
        sync: crate::graphics::synchronization::NativeSemaphore,
    ) -> Result<(), crate::graphics::synchronization::NativeSemaphore> {
        self.queue.enqueue_wait(sync)
    }
    fn stop_worker(&mut self) {
        self.queue.close();

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }

    fn discard_transfers(&self, gl: &glow::Context) {
        self.queue.discard_waits(gl);
        while let Ok(Some(transfer)) = self.receiver.receive() {
            transfer.resource.destroy(gl);

            transfer
                .handle
                .complete(Err(SharedContextError::UploadCancelled));
        }
    }

    pub(crate) fn shutdown(&mut self, gl: &glow::Context) {
        self.stop_worker();
        self.discard_transfers(gl);
    }
}

impl Drop for SharedGpuContext {
    fn drop(&mut self) {
        if self.worker.is_none() {
            return;
        }

        self.stop_worker();

        self.window.make_current();

        if self.window.is_current() {
            let gl = unsafe {
                glow::Context::from_loader_function(|name| {
                    self.window
                        .get_proc_address(name)
                        .map_or(std::ptr::null(), |ptr| ptr as *const std::ffi::c_void)
                })
            };

            self.discard_transfers(&gl);

            glfw::make_context_current(None);
        }
    }
}
