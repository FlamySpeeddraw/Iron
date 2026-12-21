use super::{JobHandle, JobSystem, ThreadPoolResult};

pub struct TaskScheduler<'a> {
    jobs: &'a JobSystem,
}

impl<'a> TaskScheduler<'a> {
    pub const fn new(jobs: &'a JobSystem) -> Self {
        Self { jobs }
    }

    pub fn worker_count(&self) -> usize {
        self.jobs.worker_count()
    }

    pub fn schedule<F, T>(&self, task: F) -> ThreadPoolResult<JobHandle<T>>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        self.jobs.submit(task)
    }

    pub fn schedule_all<I, F, T>(&self, tasks: I) -> ThreadPoolResult<Vec<JobHandle<T>>>
    where
        I: IntoIterator<Item = F>,
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        tasks.into_iter().map(|task| self.schedule(task)).collect()
    }

    pub fn wait_all<T>(handles: Vec<JobHandle<T>>) -> ThreadPoolResult<Vec<T>> {
        let mut results = Vec::with_capacity(handles.len());
        let mut error = None;

        for handle in handles {
            match handle.wait() {
                Ok(result) => results.push(result),
                Err(current_error) => {
                    error.get_or_insert(current_error);
                }
            }
        }

        match error {
            Some(error) => Err(error),
            None => Ok(results),
        }
    }

    pub fn execute_all<I, F, T>(&self, tasks: I) -> ThreadPoolResult<Vec<T>>
    where
        I: IntoIterator<Item = F>,
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        Self::wait_all(self.schedule_all(tasks)?)
    }
}
