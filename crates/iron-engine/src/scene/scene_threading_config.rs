#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneThreadingConfig {
    pub worker_count: usize,
    pub parallel_transforms: bool,
    pub parallel_render_queue: bool,
    pub minimum_transform_items: usize,
    pub minimum_render_items: usize,
}

impl Default for SceneThreadingConfig {
    fn default() -> Self {
        Self {
            worker_count: crate::ThreadPool::recommended_worker_count(),
            parallel_transforms: true,
            parallel_render_queue: true,
            minimum_transform_items: 1024,
            minimum_render_items: 1024,
        }
    }
}

impl SceneThreadingConfig {
    pub fn is_valid(&self) -> bool {
        self.worker_count > 0
    }
}
