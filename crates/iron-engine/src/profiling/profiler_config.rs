use super::GpuProfilerConfig;

#[derive(Debug, Clone, Copy)]
pub struct ProfilerConfig {
    pub enabled: bool,
    pub cpu_enabled: bool,
    pub gpu: GpuProfilerConfig,
    pub draw_statistics_enabled: bool,
    pub resource_metrics_enabled: bool,
    pub history_capacity: usize,
}

impl Default for ProfilerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            cpu_enabled: true,
            gpu: GpuProfilerConfig::default(),
            draw_statistics_enabled: true,
            resource_metrics_enabled: true,
            history_capacity: 600,
        }
    }
}
