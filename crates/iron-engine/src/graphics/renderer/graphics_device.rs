use crate::{
    CpuProfiler, GpuProfilerStatistics, GpuSubmissionStatistics, PerformanceHistory,
    PerformanceSnapshot, ResourceStatistics,
};

#[derive(Clone, Copy)]
pub struct GraphicsDevice<'a> {
    pub(crate) renderer: &'a dyn DeviceMetrics,
}

impl<'a> GraphicsDevice<'a> {
    pub fn inspect_resources(self) -> crate::ResourceInventory {
        self.renderer.inspect_resources()
    }
    pub fn resource_statistics(self) -> ResourceStatistics {
        self.renderer.resource_statistics()
    }

    pub fn submission_statistics(self) -> GpuSubmissionStatistics {
        self.renderer.submission_statistics()
    }

    pub fn profiling_enabled(self) -> bool {
        self.renderer.profiling_enabled()
    }

    pub fn cpu_profiler(self) -> &'a CpuProfiler {
        self.renderer.cpu_profiler()
    }

    pub fn performance_history(self) -> &'a PerformanceHistory {
        self.renderer.performance_history()
    }

    pub fn performance_snapshot(self) -> Option<PerformanceSnapshot> {
        self.renderer.performance_snapshot()
    }

    pub fn gpu_profiler_statistics(self) -> Option<&'a GpuProfilerStatistics> {
        self.renderer.gpu_profiler_statistics()
    }
}

pub(crate) trait DeviceMetrics {
    fn inspect_resources(&self) -> crate::ResourceInventory;
    fn resource_statistics(&self) -> ResourceStatistics;
    fn submission_statistics(&self) -> GpuSubmissionStatistics;
    fn profiling_enabled(&self) -> bool;
    fn cpu_profiler(&self) -> &CpuProfiler;
    fn performance_history(&self) -> &PerformanceHistory;
    fn performance_snapshot(&self) -> Option<PerformanceSnapshot>;
    fn gpu_profiler_statistics(&self) -> Option<&GpuProfilerStatistics>;
}
