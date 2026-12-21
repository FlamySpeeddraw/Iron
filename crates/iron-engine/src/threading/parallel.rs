use std::sync::Arc;

use super::{JobSystem, TaskScheduler, ThreadPoolResult};

pub struct Parallel;

impl Parallel {
    pub fn chunk_size(item_count: usize, worker_count: usize) -> usize {
        item_count.div_ceil(worker_count.max(1)).max(1)
    }

    pub fn map<T, R, F>(jobs: &JobSystem, items: Vec<T>, operation: F) -> ThreadPoolResult<Vec<R>>
    where
        T: Send + 'static,
        R: Send + 'static,
        F: Fn(T) -> R + Send + Sync + 'static,
    {
        if items.is_empty() {
            return Ok(Vec::new());
        }

        let chunk_size = Self::chunk_size(items.len(), jobs.worker_count());

        let operation = Arc::new(operation);
        let scheduler = TaskScheduler::new(jobs);
        let mut handles = Vec::new();
        let mut items = items.into_iter();

        loop {
            let chunk: Vec<T> = items.by_ref().take(chunk_size).collect();

            if chunk.is_empty() {
                break;
            }

            let operation = Arc::clone(&operation);

            handles.push(scheduler.schedule(move || {
                chunk
                    .into_iter()
                    .map(|item| operation(item))
                    .collect::<Vec<R>>()
            })?);
        }

        Ok(TaskScheduler::wait_all(handles)?
            .into_iter()
            .flatten()
            .collect())
    }

    pub fn for_each<T, F>(jobs: &JobSystem, items: Vec<T>, operation: F) -> ThreadPoolResult<()>
    where
        T: Send + 'static,
        F: Fn(T) + Send + Sync + 'static,
    {
        Self::map(jobs, items, operation)?;

        Ok(())
    }

    pub fn filter<T, F>(jobs: &JobSystem, items: Vec<T>, predicate: F) -> ThreadPoolResult<Vec<T>>
    where
        T: Send + 'static,
        F: Fn(&T) -> bool + Send + Sync + 'static,
    {
        Self::filter_map(jobs, items, move |item| {
            if predicate(&item) { Some(item) } else { None }
        })
    }

    pub fn filter_map<T, R, F>(
        jobs: &JobSystem,
        items: Vec<T>,
        operation: F,
    ) -> ThreadPoolResult<Vec<R>>
    where
        T: Send + 'static,
        R: Send + 'static,
        F: Fn(T) -> Option<R> + Send + Sync + 'static,
    {
        Ok(Self::map(jobs, items, operation)?
            .into_iter()
            .flatten()
            .collect())
    }
}
