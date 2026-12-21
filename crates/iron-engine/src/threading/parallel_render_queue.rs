use super::{JobSystem, Parallel, ThreadPoolResult};

pub struct ParallelRenderQueue {
    minimum_items: usize,
}

impl Default for ParallelRenderQueue {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl ParallelRenderQueue {
    pub const fn new(minimum_items: usize) -> Self {
        Self { minimum_items }
    }

    pub const fn minimum_items(&self) -> usize {
        self.minimum_items
    }

    pub fn set_minimum_items(&mut self, minimum_items: usize) {
        self.minimum_items = minimum_items;
    }

    pub fn build<T, R, F>(
        &self,
        jobs: &JobSystem,
        items: Vec<T>,
        operation: F,
    ) -> ThreadPoolResult<Vec<R>>
    where
        T: Send + 'static,
        R: Send + 'static,
        F: Fn(T) -> Option<R> + Send + Sync + 'static,
    {
        if items.len() < self.minimum_items || jobs.worker_count() <= 1 {
            return Ok(items.into_iter().filter_map(operation).collect());
        }

        Parallel::filter_map(jobs, items, operation)
    }

    pub fn build_sorted<T, R, K, F, S>(
        &self,
        jobs: &JobSystem,
        items: Vec<T>,
        operation: F,
        sort_key: S,
    ) -> ThreadPoolResult<Vec<R>>
    where
        T: Send + 'static,
        R: Send + 'static,
        K: Ord,
        F: Fn(T) -> Option<R> + Send + Sync + 'static,
        S: FnMut(&R) -> K,
    {
        let mut queue = self.build(jobs, items, operation)?;

        queue.sort_by_key(sort_key);

        Ok(queue)
    }
}
