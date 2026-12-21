use super::{JobSystem, Parallel, ThreadPoolResult};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ParallelCullingStatistics {
    pub tested: usize,
    pub visible: usize,
    pub culled: usize,
}

impl ParallelCullingStatistics {
    pub fn visibility_ratio(self) -> f64 {
        if self.tested == 0 {
            return 0.0;
        }

        self.visible as f64 / self.tested as f64
    }

    pub fn culling_ratio(self) -> f64 {
        if self.tested == 0 {
            return 0.0;
        }

        self.culled as f64 / self.tested as f64
    }
}

pub struct ParallelCullingResult<T> {
    pub visible: Vec<T>,
    pub statistics: ParallelCullingStatistics,
}

pub struct ParallelCulling {
    minimum_items: usize,
}

impl Default for ParallelCulling {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl ParallelCulling {
    pub const fn new(minimum_items: usize) -> Self {
        Self { minimum_items }
    }

    pub const fn minimum_items(&self) -> usize {
        self.minimum_items
    }

    pub fn set_minimum_items(&mut self, minimum_items: usize) {
        self.minimum_items = minimum_items;
    }

    pub fn cull<T, F>(
        &self,
        jobs: &JobSystem,
        items: Vec<T>,
        is_visible: F,
    ) -> ThreadPoolResult<ParallelCullingResult<T>>
    where
        T: Send + 'static,
        F: Fn(&T) -> bool + Send + Sync + 'static,
    {
        let tested = items.len();

        let visible = if tested < self.minimum_items || jobs.worker_count() <= 1 {
            items.into_iter().filter(is_visible).collect::<Vec<T>>()
        } else {
            Parallel::filter(jobs, items, is_visible)?
        };

        let statistics = ParallelCullingStatistics {
            tested,
            visible: visible.len(),
            culled: tested - visible.len(),
        };

        Ok(ParallelCullingResult {
            visible,
            statistics,
        })
    }
}
