#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceStatistics {
    pub live_resources: usize,
    pub estimated_gpu_bytes: u64,
    pub unmeasured_resources: usize,
    pub deferred_resources: usize,
}
