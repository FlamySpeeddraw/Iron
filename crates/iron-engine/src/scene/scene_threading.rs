use crate::{JobSystem, ThreadPoolResult};

use super::SceneThreadingConfig;

pub struct SceneThreading {
    config: SceneThreadingConfig,
    jobs: JobSystem,
}

impl SceneThreading {
    pub fn new(config: SceneThreadingConfig) -> ThreadPoolResult<Self> {
        Ok(Self {
            config,
            jobs: JobSystem::new(config.worker_count)?,
        })
    }

    pub const fn config(&self) -> SceneThreadingConfig {
        self.config
    }

    pub fn jobs(&self) -> &JobSystem {
        &self.jobs
    }

    pub fn worker_count(&self) -> usize {
        self.jobs.worker_count()
    }

    pub fn should_parallelize_transforms(&self, count: usize) -> bool {
        self.config.parallel_transforms
            && self.worker_count() > 1
            && count >= self.config.minimum_transform_items
    }

    pub fn should_parallelize_render_queue(&self, count: usize) -> bool {
        self.config.parallel_render_queue
            && self.worker_count() > 1
            && count >= self.config.minimum_render_items
    }
}
