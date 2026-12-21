use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
};

use super::{ThreadPoolError, ThreadPoolResult, job::Job};

#[derive(Default)]
struct PoolState {
    jobs: VecDeque<Job>,
    closed: bool,
    active_jobs: usize,
}

#[derive(Default)]
struct SharedState {
    state: Mutex<PoolState>,
    available: Condvar,
    idle: Condvar,
}

pub struct ThreadPool {
    shared: Arc<SharedState>,
    workers: Vec<JoinHandle<()>>,
}

impl ThreadPool {
    pub fn new(worker_count: usize) -> ThreadPoolResult<Self> {
        if worker_count == 0 {
            return Err(ThreadPoolError::InvalidWorkerCount);
        }

        let mut pool = Self {
            shared: Arc::new(SharedState::default()),
            workers: Vec::with_capacity(worker_count),
        };

        for index in 0..worker_count {
            let shared = Arc::clone(&pool.shared);

            let worker = thread::Builder::new()
                .name(format!("iron-worker-{index}"))
                .spawn(move || Self::worker_loop(shared))
                .map_err(|_| ThreadPoolError::WorkerCreationFailed)?;

            pool.workers.push(worker);
        }

        Ok(pool)
    }

    pub fn automatic() -> ThreadPoolResult<Self> {
        Self::new(Self::recommended_worker_count())
    }

    pub fn recommended_worker_count() -> usize {
        thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(1)
            .saturating_sub(1)
            .max(1)
    }

    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }

    pub fn pending_jobs(&self) -> usize {
        self.shared.state.lock().unwrap().jobs.len()
    }

    pub fn active_jobs(&self) -> usize {
        self.shared.state.lock().unwrap().active_jobs
    }

    pub fn is_idle(&self) -> bool {
        let state = self.shared.state.lock().unwrap();

        state.jobs.is_empty() && state.active_jobs == 0
    }

    pub fn is_closed(&self) -> bool {
        self.shared.state.lock().unwrap().closed
    }

    pub fn execute<F>(&self, job: F) -> ThreadPoolResult<()>
    where
        F: FnOnce() + Send + 'static,
    {
        let mut state = self.shared.state.lock().unwrap();

        if state.closed {
            return Err(ThreadPoolError::PoolClosed);
        }

        state.jobs.push_back(Box::new(job));

        drop(state);

        self.shared.available.notify_one();

        Ok(())
    }

    pub fn wait_idle(&self) {
        let state = self.shared.state.lock().unwrap();

        drop(
            self.shared
                .idle
                .wait_while(state, |state| {
                    !state.jobs.is_empty() || state.active_jobs != 0
                })
                .unwrap(),
        );
    }

    pub fn shutdown(&mut self) {
        {
            let mut state = self.shared.state.lock().unwrap();
            state.closed = true;
        }

        self.shared.available.notify_all();

        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }

    fn worker_loop(shared: Arc<SharedState>) {
        loop {
            let job = {
                let state = shared.state.lock().unwrap();

                let mut state = shared
                    .available
                    .wait_while(state, |state| state.jobs.is_empty() && !state.closed)
                    .unwrap();

                if state.closed && state.jobs.is_empty() {
                    return;
                }

                let job = state.jobs.pop_front();

                if job.is_some() {
                    state.active_jobs += 1;
                }

                job
            };

            if let Some(job) = job {
                let _ = catch_unwind(AssertUnwindSafe(job));

                let mut state = shared.state.lock().unwrap();

                state.active_jobs -= 1;

                if state.jobs.is_empty() && state.active_jobs == 0 {
                    shared.idle.notify_all();
                }
            }
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.shutdown();
    }
}
