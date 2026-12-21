use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::mpsc,
};

use super::{JobHandle, ThreadPool, ThreadPoolError, ThreadPoolResult};

pub struct JobSystem {
    pool: ThreadPool,
}

impl JobSystem {
    pub fn new(worker_count: usize) -> ThreadPoolResult<Self> {
        Ok(Self {
            pool: ThreadPool::new(worker_count)?,
        })
    }

    pub fn automatic() -> ThreadPoolResult<Self> {
        Ok(Self {
            pool: ThreadPool::automatic()?,
        })
    }

    pub fn pool(&self) -> &ThreadPool {
        &self.pool
    }

    pub fn worker_count(&self) -> usize {
        self.pool.worker_count()
    }

    pub fn submit<F, T>(&self, job: F) -> ThreadPoolResult<JobHandle<T>>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();

        self.pool.execute(move || {
            let result =
                catch_unwind(AssertUnwindSafe(job)).map_err(|_| ThreadPoolError::JobPanicked);

            let _ = sender.send(result);
        })?;

        Ok(JobHandle::new(receiver))
    }

    pub fn execute<F>(&self, job: F) -> ThreadPoolResult<()>
    where
        F: FnOnce() + Send + 'static,
    {
        self.pool.execute(job)
    }

    pub fn wait_idle(&self) {
        self.pool.wait_idle();
    }

    pub fn shutdown(&mut self) {
        self.pool.shutdown();
    }
}
