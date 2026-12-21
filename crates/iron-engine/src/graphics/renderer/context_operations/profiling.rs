use crate::profiling::{
    CpuProfiler, GpuProfilerStatistics, GpuTimerId, PerformanceHistory, PerformanceSnapshot,
    ProfilerConfig,
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub(crate) fn record_pool_activity(&mut self, created: usize, reused: usize) {
        if let Some(metrics) = self.renderer.profiler.resource_metrics() {
            metrics.pool_allocations = metrics.pool_allocations.saturating_add(created);
            metrics.pool_reuses = metrics.pool_reuses.saturating_add(reused);
        }
    }

    pub fn configure_profiler(&mut self, config: ProfilerConfig) -> Result<(), String> {
        self.ensure_current();

        self.renderer.configure_profiler(config)
    }

    pub fn cpu_profiler(&self) -> &CpuProfiler {
        self.device().cpu_profiler()
    }

    pub fn performance_history(&self) -> &PerformanceHistory {
        self.device().performance_history()
    }

    pub fn performance_snapshot(&self) -> Option<PerformanceSnapshot> {
        self.device().performance_snapshot()
    }

    pub fn gpu_profiler_statistics(&self) -> Option<&GpuProfilerStatistics> {
        self.device().gpu_profiler_statistics()
    }

    pub fn begin_gpu_profile(&mut self, name: &str) -> Option<GpuTimerId> {
        self.ensure_current();

        self.renderer.begin_gpu_profile(name)
    }

    pub fn end_gpu_profile(&mut self, timer: GpuTimerId) -> bool {
        self.ensure_current();

        self.renderer.end_gpu_profile(timer)
    }

    pub fn profile_render_pass<F, R>(&mut self, name: &str, operation: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        if !self.renderer.profiling_enabled() {
            return operation(self);
        }
        let _scope = self.cpu_profiler().scope(name);

        let timer = self.begin_gpu_profile(name);

        let result = operation(self);

        if let Some(timer) = timer {
            self.end_gpu_profile(timer);
        }

        result
    }
}
