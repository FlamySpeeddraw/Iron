use std::{
    collections::VecDeque,
    sync::{Condvar, Mutex},
};

use super::{
    GpuUploadHandle, GpuUploadId, GpuUploadRequest, SharedContextError, SharedContextResult,
};

pub struct GpuUploadTask {
    pub handle: GpuUploadHandle,
    pub request: GpuUploadRequest,
}

#[derive(Default)]
struct QueueState {
    tasks: VecDeque<GpuUploadTask>,
    next_id: u64,
    closed: bool,
}

#[derive(Default)]
pub struct GpuUploadQueue {
    state: Mutex<QueueState>,
    available: Condvar,
}

impl GpuUploadQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.state.lock().unwrap().tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_closed(&self) -> bool {
        self.state.lock().unwrap().closed
    }

    pub fn pending_bytes(&self) -> usize {
        self.state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .fold(0usize, |total, task| {
                total.saturating_add(task.request.byte_count())
            })
    }

    pub fn submit(&self, request: GpuUploadRequest) -> SharedContextResult<GpuUploadHandle> {
        self.submit_measured(request, false)
    }

    pub(crate) fn submit_measured(
        &self,
        request: GpuUploadRequest,
        measure_transfer: bool,
    ) -> SharedContextResult<GpuUploadHandle> {
        if !request.is_valid() {
            return Err(SharedContextError::InvalidUploadData);
        }

        let mut state = self.state.lock().unwrap();

        if state.closed {
            return Err(SharedContextError::WorkerClosed);
        }

        let id = GpuUploadId(state.next_id);

        state.next_id = state
            .next_id
            .checked_add(1)
            .ok_or(SharedContextError::WorkerClosed)?;

        let handle = GpuUploadHandle::new(id, measure_transfer);

        state.tasks.push_back(GpuUploadTask {
            handle: handle.clone(),
            request,
        });

        drop(state);

        self.available.notify_one();

        Ok(handle)
    }

    pub fn receive(&self) -> Option<GpuUploadTask> {
        let mut state = self.state.lock().unwrap();

        loop {
            state = self
                .available
                .wait_while(state, |state| state.tasks.is_empty() && !state.closed)
                .unwrap();

            let task = state.tasks.pop_front()?;

            if task.handle.start() {
                return Some(task);
            }
        }
    }

    pub fn close(&self) {
        {
            let mut state = self.state.lock().unwrap();

            state.closed = true;

            for task in state.tasks.drain(..) {
                task.handle.cancel();
            }
        }

        self.available.notify_all();
    }
}

impl Drop for GpuUploadQueue {
    fn drop(&mut self) {
        self.close();
    }
}
