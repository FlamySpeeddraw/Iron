use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
    thread::{self, JoinHandle},
};

use super::{
    GpuUploadHandle, GpuUploadQueue, GpuUploadRequest, GpuUploadResult, GpuUploadedResourceKind,
    SharedContextError, SharedContextResult,
};

pub struct GpuUploadWorker {
    queue: Arc<GpuUploadQueue>,
    thread: Option<JoinHandle<()>>,
}

impl GpuUploadWorker {
    pub fn spawn<F>(mut upload: F) -> SharedContextResult<Self>
    where
        F: FnMut(GpuUploadRequest) -> SharedContextResult<(GpuUploadedResourceKind, usize)>
            + Send
            + 'static,
    {
        let queue = Arc::new(GpuUploadQueue::new());

        let worker_queue = Arc::clone(&queue);

        let thread = thread::Builder::new()
            .name("iron-gpu-upload".into())
            .spawn(move || {
                while let Some(task) = worker_queue.receive() {
                    let result = catch_unwind(AssertUnwindSafe(|| upload(task.request)));

                    match result {
                        Ok(Ok((kind, uploaded_bytes))) => {
                            task.handle.synchronize();

                            task.handle.complete(Ok(GpuUploadResult {
                                id: task.handle.id(),
                                kind,
                                uploaded_bytes,
                                resource: None,
                            }));
                        }

                        Ok(Err(error)) => {
                            task.handle.complete(Err(error));
                        }

                        Err(_) => {
                            task.handle
                                .complete(Err(SharedContextError::WorkerPanicked));

                            worker_queue.close();

                            break;
                        }
                    }
                }
            })
            .map_err(|_| SharedContextError::WorkerCreationFailed)?;

        Ok(Self {
            queue,
            thread: Some(thread),
        })
    }

    pub fn queue(&self) -> &GpuUploadQueue {
        &self.queue
    }

    pub fn submit(&self, request: GpuUploadRequest) -> SharedContextResult<GpuUploadHandle> {
        self.queue.submit(request)
    }

    pub fn shutdown(&mut self) {
        self.queue.close();

        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for GpuUploadWorker {
    fn drop(&mut self) {
        self.shutdown();
    }
}
