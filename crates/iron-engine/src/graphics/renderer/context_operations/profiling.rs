use crate::profiling::{
    CpuProfiler, GpuProfilerStatistics, GpuTimerId, PerformanceHistory, PerformanceSnapshot,
    ProfilerConfig,
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn configure_profiler(&mut self, config: ProfilerConfig) -> Result<(), String> {
        self.ensure_current();

        self.renderer.configure_profiler(config)
    }

    pub fn cpu_profiler(&self) -> &CpuProfiler {
        self.renderer.cpu_profiler()
    }

    pub fn performance_history(&self) -> &PerformanceHistory {
        self.renderer.performance_history()
    }

    pub fn performance_snapshot(&self) -> Option<PerformanceSnapshot> {
        self.renderer.performance_snapshot()
    }

    pub fn gpu_profiler_statistics(&self) -> Option<&GpuProfilerStatistics> {
        self.renderer.gpu_profiler_statistics()
    }

    pub fn begin_gpu_profile(&mut self, name: &'static str) -> Option<GpuTimerId> {
        self.ensure_current();

        self.renderer.begin_gpu_profile(name)
    }

    pub fn end_gpu_profile(&mut self, timer: GpuTimerId) -> bool {
        self.ensure_current();

        self.renderer.end_gpu_profile(timer)
    }

    pub fn profile_render_pass<F, R>(&mut self, name: &'static str, operation: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        let profiler = self.cpu_profiler().clone();
        let _scope = profiler.scope(name);

        let timer = self.begin_gpu_profile(name);

        let result = operation(self);

        if let Some(timer) = timer {
            self.end_gpu_profile(timer);
        }

        result
    }
}
