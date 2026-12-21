use super::{
    GpuTransferStatistics, GpuUploadQueue, GpuUploadTask, SharedContextError, SharedContextResult,
    gpu_native_upload::GpuNativeUpload,
    gpu_pending_upload::GpuPendingUpload,
    gpu_resource_transfer::{GpuResourceTransfer, GpuResourceTransferSender},
    staging_pool::{SLOT_BYTES, SLOTS, StagingPool},
    staging_ring::StagingRing,
};

pub(crate) struct GpuNativeWorker;
impl GpuNativeWorker {
    pub(super) fn run(
        pool: &StagingPool<'_>,
        queue: &GpuUploadQueue,
        sender: &GpuResourceTransferSender,
    ) {
        let mut ring = StagingRing::<GpuPendingUpload>::new();
        let mut tasks = Vec::with_capacity(32);
        let mut stats = pool.statistics();
        let mut used = [false; SLOTS];
        let error = loop {
            if queue.is_closed() {
                break SharedContextError::UploadCancelled;
            }
            if let Some(slot) = ring.next_slot() {
                if let Some(sync) = queue.receive_group(&mut tasks, ring.len() == 0, SLOT_BYTES) {
                    if let Err(error) = sync.wait(pool.gl) {
                        break SharedContextError::SynchronizationFailed(error.to_string());
                    }
                    stats.queue_waits += 1;
                    queue.publish(stats);
                    continue;
                }
                if !tasks.is_empty() {
                    if tasks[0].request.byte_count() <= SLOT_BYTES
                        && std::mem::replace(&mut used[slot], true)
                    {
                        stats.slot_reuses += 1
                    }
                    match Self::submit(pool, slot, &mut tasks, &mut stats) {
                        Ok(group) => ring.push(group),
                        Err(error) => break error,
                    }
                    stats.submitted_groups += 1;
                    stats.peak_in_flight = stats.peak_in_flight.max(ring.len());
                    queue.publish(stats);
                }
            }
            if let Some(group) = ring.front() {
                match group.ready(pool.gl, ring.next_slot().is_none() || queue.is_empty()) {
                    Ok(true) => {
                        stats.completed_groups += 1;
                        queue.publish(stats);
                        ring.pop().unwrap().complete(pool.gl, sender);
                    }
                    Ok(false) => (),
                    Err(error) => break error,
                }
            }
        };
        queue.close();
        while let Some(group) = ring.pop() {
            group.cancel(pool.gl, &error)
        }
    }

    fn submit(
        pool: &StagingPool<'_>,
        slot: usize,
        tasks: &mut Vec<GpuUploadTask>,
        stats: &mut GpuTransferStatistics,
    ) -> SharedContextResult<GpuPendingUpload> {
        let start = tasks
            .iter()
            .any(|t| t.handle.measure_transfer)
            .then(std::time::Instant::now);
        let mut transfers = Vec::with_capacity(tasks.len());
        let mut offset = 0usize;
        for GpuUploadTask { handle, request } in tasks.drain(..) {
            let uploaded_bytes = request.byte_count();
            let staging = if uploaded_bytes <= SLOT_BYTES {
                offset = offset.next_multiple_of(4);
                let result = pool.stage(slot, offset, request.data()).map(Some);
                offset += uploaded_bytes;
                result
            } else {
                Ok(None)
            };
            match staging.and_then(|slice| GpuNativeUpload::execute(pool.gl, request, slice)) {
                Ok(resource) => {
                    if uploaded_bytes <= SLOT_BYTES {
                        stats.staged_commands += 1;
                        stats.staged_bytes += uploaded_bytes as u64;
                    } else {
                        stats.direct_commands += 1;
                    }
                    handle.synchronize();
                    transfers.push(GpuResourceTransfer {
                        handle,
                        resource,
                        uploaded_bytes,
                        elapsed: None,
                    });
                }
                Err(error) => {
                    handle.complete(Err(error));
                }
            }
        }
        GpuPendingUpload::new(pool.gl, transfers, start)
    }
}
