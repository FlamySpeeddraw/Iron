use super::{
    GpuUploadQueue, SharedContextError,
    gpu_native_upload::GpuNativeUpload,
    gpu_pending_upload::GpuPendingUpload,
    gpu_resource_transfer::{GpuResourceTransfer, GpuResourceTransferSender},
};

pub(crate) struct GpuNativeWorker;

impl GpuNativeWorker {
    pub(crate) fn run(
        gl: &glow::Context,
        queue: &GpuUploadQueue,
        sender: &GpuResourceTransferSender,
    ) {
        while let Some(task) = queue.receive() {
            let uploaded_bytes = task.request.byte_count();

            let start = task.handle.measure_transfer.then(std::time::Instant::now);
            let resource = match GpuNativeUpload::execute(gl, task.request) {
                Ok(resource) => resource,
                Err(error) => {
                    task.handle.complete(Err(error));

                    continue;
                }
            };

            let pending =
                match GpuPendingUpload::new(gl, task.handle.clone(), resource, uploaded_bytes) {
                    Ok(pending) => pending,
                    Err(error) => {
                        task.handle.complete(Err(error));

                        continue;
                    }
                };

            loop {
                match pending.is_ready(gl) {
                    Ok(true) => {
                        let transfer = GpuResourceTransfer {
                            elapsed: start.map(|time| time.elapsed()),
                            handle: pending.handle().clone(),
                            uploaded_bytes: pending.uploaded_bytes(),
                            resource: pending.into_resource(gl),
                        };

                        if let Err(transfer) = sender.send(transfer) {
                            transfer.resource.destroy(gl);

                            transfer
                                .handle
                                .complete(Err(SharedContextError::WorkerClosed));
                        }

                        break;
                    }

                    Ok(false) => {
                        if queue.is_closed() {
                            pending.destroy(gl);

                            task.handle
                                .complete(Err(SharedContextError::UploadCancelled));

                            break;
                        }

                        std::thread::sleep(std::time::Duration::from_micros(100));
                    }

                    Err(error) => {
                        pending.destroy(gl);

                        task.handle.complete(Err(error));

                        break;
                    }
                }
            }
        }
    }
}
