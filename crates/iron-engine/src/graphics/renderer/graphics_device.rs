use super::Renderer;
use crate::{
    CpuProfiler, GpuProfilerStatistics, GpuSubmissionStatistics, PerformanceHistory,
    PerformanceSnapshot, ResourceStatistics,
};

#[derive(Clone, Copy)]
pub struct GraphicsDevice<'a> {
    pub(super) renderer: &'a Renderer,
}

impl<'a> GraphicsDevice<'a> {
    pub fn resource_statistics(self) -> ResourceStatistics {
        self.renderer.resource_statistics()
    }

    pub fn submission_statistics(self) -> GpuSubmissionStatistics {
        self.renderer.gpu_submission_statistics()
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
