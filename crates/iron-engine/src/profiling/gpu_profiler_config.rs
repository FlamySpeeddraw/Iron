#[derive(Debug, Clone, Copy)]
pub struct GpuProfilerConfig {
    pub enabled: bool,
    pub initial_query_capacity: usize,
    pub max_queries: usize,
    pub max_results_per_poll: usize,
}

impl Default for GpuProfilerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            initial_query_capacity: 64,
            max_queries: 1024,
            max_results_per_poll: 128,
        }
    }
}

impl GpuProfilerConfig {
    pub fn normalized(self) -> Self {
        let max_queries = self.max_queries.max(2);

        Self {
            enabled: self.enabled,
            initial_query_capacity: self.initial_query_capacity.min(max_queries),
            max_queries,
            max_results_per_poll: self.max_results_per_poll.max(1),
        }
    }
}
