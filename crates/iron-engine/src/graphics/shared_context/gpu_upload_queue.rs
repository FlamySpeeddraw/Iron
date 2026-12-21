use crate::graphics::synchronization::NativeSemaphore;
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
    waits: VecDeque<(u64, NativeSemaphore)>,
    next_id: u64,
    closed: bool,
    statistics: super::GpuTransferStatistics,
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

    pub fn submit_batch(
        &self,
        batch: super::GpuUploadBatch,
    ) -> SharedContextResult<Vec<GpuUploadHandle>> {
        self.submit_batch_measured(batch, false)
    }

    pub(crate) fn submit_batch_measured(
        &self,
        batch: super::GpuUploadBatch,
        measure_transfer: bool,
    ) -> SharedContextResult<Vec<GpuUploadHandle>> {
        let commands = batch.commands;
        if commands.is_empty() || commands.iter().any(|request| !request.is_valid()) {
            return Err(SharedContextError::InvalidUploadData);
        }
        let mut handles = Vec::with_capacity(commands.len());
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(SharedContextError::WorkerClosed);
        }
        let end = state
            .next_id
            .checked_add(commands.len() as u64)
            .ok_or(SharedContextError::WorkerClosed)?;
        for (id, request) in (state.next_id..end).zip(commands) {
            let handle = GpuUploadHandle::new(GpuUploadId(id), measure_transfer);
            state.tasks.push_back(GpuUploadTask {
                handle: handle.clone(),
                request,
            });
            handles.push(handle);
        }
        state.next_id = end;
        drop(state);
        self.available.notify_all();
        Ok(handles)
    }

    pub(crate) fn publish(&self, statistics: super::GpuTransferStatistics) {
        self.state.lock().unwrap().statistics = statistics;
    }

    pub(crate) fn statistics(&self) -> super::GpuTransferStatistics {
        self.state.lock().unwrap().statistics
    }

    pub(super) fn enqueue_wait(&self, sync: NativeSemaphore) -> Result<(), NativeSemaphore> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(sync);
        }
        let boundary = state.next_id;
        state.waits.push_back((boundary, sync));
        drop(state);
        self.available.notify_one();
        Ok(())
    }
    pub(super) fn discard_waits(&self, gl: &glow::Context) {
        for (_, sync) in self.state.lock().unwrap().waits.drain(..) {
            sync.destroy(gl)
        }
    }
    pub(crate) fn receive_group(
        &self,
        group: &mut Vec<GpuUploadTask>,
        wait: bool,
        capacity: usize,
    ) -> Option<NativeSemaphore> {
        let mut state = self.state.lock().unwrap();
        let mut used = 0usize;
        loop {
            if group.is_empty() && wait {
                state = self
                    .available
                    .wait_while(state, |state| {
                        state.tasks.is_empty() && state.waits.is_empty() && !state.closed
                    })
                    .unwrap();
            }
            if let Some((boundary, _)) = state.waits.front()
                && state
                    .tasks
                    .front()
                    .is_none_or(|t| t.handle.id().value() >= *boundary)
            {
                if group.is_empty() {
                    return state.waits.pop_front().map(|(_, sync)| sync);
                }
                break;
            }
            let Some(task) = state.tasks.front() else {
                break;
            };
            let size = task.request.byte_count();
            let offset = used.next_multiple_of(4);
            if !group.is_empty() && (group.len() >= 32 || size > capacity.saturating_sub(offset)) {
                break;
            }
            let task = state.tasks.pop_front().unwrap();
            if task.handle.start() {
                group.push(task);
                if size >= capacity {
                    break;
                }
                used = offset + size;
            }
        }
        None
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
