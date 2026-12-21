use super::{DrawStatistics, FrameSample, ResourcePerformanceMetrics};

#[derive(Debug, Clone, Copy, Default)]
pub struct PerformanceSnapshot {
    pub frame: FrameSample,
    pub drawing: DrawStatistics,
    pub resources: ResourcePerformanceMetrics,
}
