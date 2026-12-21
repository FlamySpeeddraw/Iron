use crate::profiling::{
    CpuProfiler, GpuProfilerStatistics, GpuTimerId, PerformanceHistory, PerformanceSnapshot,
    ProfilerConfig,
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn configure_profiler(&mut self, config: ProfilerConfig) -> Result<(), String> {
        self.profiler.configure(&self.gl, config)
    }

    pub(crate) fn cpu_profiler(&self) -> &CpuProfiler {
        self.profiler.cpu()
    }

    pub(crate) fn performance_history(&self) -> &PerformanceHistory {
        self.profiler.history()
    }

    pub(crate) fn performance_snapshot(&self) -> Option<PerformanceSnapshot> {
        self.profiler.latest()
    }

    pub(crate) fn gpu_profiler_statistics(&self) -> Option<&GpuProfilerStatistics> {
        self.profiler.gpu().map(|gpu| gpu.statistics())
    }

    pub(crate) fn begin_gpu_profile(&mut self, name: &'static str) -> Option<GpuTimerId> {
        if name == "frame" {
            return None;
        }

        self.profiler.begin_gpu_scope(&self.gl, name)
    }

    pub(crate) fn end_gpu_profile(&mut self, timer: GpuTimerId) -> bool {
        self.profiler.end_gpu_scope(&self.gl, timer)
    }

    pub(crate) fn profiling_enabled(&self) -> bool {
        self.profiler.enabled()
    }

    pub(crate) fn record_presentation(&mut self, duration: std::time::Duration) {
        self.profiler.record_presentation(duration);
    }
}
