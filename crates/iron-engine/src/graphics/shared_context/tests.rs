use super::*;

#[test]
fn valid_texture_request() {
    let request = GpuUploadRequest::texture_rgba8(16, 16, vec![255; 16 * 16 * 4], true);

    assert!(request.is_valid());
    assert_eq!(request.byte_count(), 1024);
}

#[test]
fn invalid_texture_request() {
    let request = GpuUploadRequest::texture_rgba8(16, 16, vec![255; 32], false);

    assert!(!request.is_valid());
}

#[test]
fn valid_buffer_request() {
    let request = GpuUploadRequest::buffer(
        GpuBufferUploadKind::Vertex,
        GpuUploadUsage::Static,
        vec![0; 128],
    );

    assert!(request.is_valid());
}

#[test]
fn invalid_buffer_request() {
    let request = GpuUploadRequest::buffer(
        GpuBufferUploadKind::Vertex,
        GpuUploadUsage::Static,
        Vec::new(),
    );

    assert!(!request.is_valid());
}

#[test]
fn upload_queue_submission() {
    let queue = GpuUploadQueue::new();

    let handle = queue
        .submit(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Vertex,
            GpuUploadUsage::Static,
            vec![0; 128],
        ))
        .unwrap();

    assert_eq!(queue.len(), 1);
    assert_eq!(queue.pending_bytes(), 128);
    assert_eq!(handle.status(), GpuUploadStatus::Pending);
}

#[test]
fn upload_cancellation() {
    let queue = GpuUploadQueue::new();

    let handle = queue
        .submit(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Uniform,
            GpuUploadUsage::Dynamic,
            vec![0; 64],
        ))
        .unwrap();

    assert!(handle.cancel());
    assert!(handle.is_finished());
    assert!(!handle.is_ready());

    assert_eq!(handle.status(), GpuUploadStatus::Cancelled,);
}

#[test]
fn upload_queue_receive() {
    let queue = GpuUploadQueue::new();

    let handle = queue
        .submit(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Vertex,
            GpuUploadUsage::Static,
            vec![0; 128],
        ))
        .unwrap();

    let task = queue.receive().unwrap();

    assert_eq!(task.handle.id(), handle.id());
    assert_eq!(handle.status(), GpuUploadStatus::Uploading);
    assert!(queue.is_empty());
    assert!(!handle.cancel());
}

#[test]
fn upload_queue_close() {
    let queue = GpuUploadQueue::new();

    let handle = queue
        .submit(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Uniform,
            GpuUploadUsage::Dynamic,
            vec![0; 64],
        ))
        .unwrap();

    queue.close();

    assert!(queue.is_closed());
    assert!(queue.is_empty());
    assert!(handle.is_finished());
    assert!(queue.receive().is_none());
}

#[test]
fn upload_worker_execution() {
    let mut worker = GpuUploadWorker::spawn(|request| {
        Ok((
            GpuUploadedResourceKind::Buffer(GpuBufferUploadKind::Vertex),
            request.byte_count(),
        ))
    })
    .unwrap();

    let handle = worker
        .queue()
        .submit(GpuUploadRequest::buffer(
            GpuBufferUploadKind::Vertex,
            GpuUploadUsage::Static,
            vec![0; 128],
        ))
        .unwrap();

    let start = std::time::Instant::now();

    while !handle.is_finished() {
        assert!(start.elapsed() < std::time::Duration::from_secs(5));

        std::thread::yield_now();
    }

    let result = handle.result().unwrap().unwrap();

    assert_eq!(result.uploaded_bytes, 128);
    assert_eq!(result.id, handle.id());
    assert!(handle.is_ready());

    worker.shutdown();
}

#[test]
fn staging_ring_preserves_in_flight_slots() {
    let mut ring = staging_ring::StagingRing::new();
    for i in 0..staging_pool::SLOTS {
        assert_eq!(ring.next_slot(), Some(i));
        ring.push(i);
    }
    assert_eq!(ring.next_slot(), None);
    for i in 0..staging_pool::SLOTS {
        assert_eq!(ring.pop(), Some(i));
        assert_eq!(ring.next_slot(), Some(i));
        ring.push(i + 10);
    }
    assert_eq!(ring.front(), Some(&10));
}

#[test]
fn upload_batch_validation_is_atomic() {
    let queue = GpuUploadQueue::new();
    assert!(queue.submit_batch(GpuUploadBatch::new()).is_err());
    let mut batch = GpuUploadBatch::new();
    batch
        .push(GpuUploadRequest::texture_rgba8(1, 1, vec![1; 4], false))
        .push(GpuUploadRequest::texture_rgba8(2, 2, vec![1; 4], false));
    assert!(queue.submit_batch(batch).is_err());
    assert!(queue.is_empty());
}

#[test]
fn transfer_groups_respect_alignment_cancellation_and_capacity() {
    let queue = GpuUploadQueue::new();
    let batch = [4, 5, 4, 12, 4]
        .into_iter()
        .map(|size| {
            GpuUploadRequest::buffer(
                GpuBufferUploadKind::Vertex,
                GpuUploadUsage::Static,
                vec![1; size],
            )
        })
        .collect();
    let handles = queue.submit_batch(batch).unwrap();
    assert!(handles[0].cancel());
    let mut tasks = Vec::new();
    for handle in &handles[1..] {
        queue.receive_group(&mut tasks, false, 10);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks.pop().unwrap().handle.id(), handle.id());
    }
    assert!(queue.is_empty());
}
