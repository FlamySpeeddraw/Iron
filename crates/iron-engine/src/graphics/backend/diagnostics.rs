#[cfg(test)]
mod tests;
use super::{GraphicsApi, GraphicsBackend};
use crate::{GpuSubmissionStatistics, PerformanceHistory, ResourceBudget, ResourceStatistics};
use std::{
    fmt::{self, Display, Formatter},
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticArea {
    Configuration,
    Backend,
    Resources,
    Shaders,
    Performance,
    Synchronization,
    Application,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug)]
pub struct Diagnostic {
    pub area: DiagnosticArea,
    pub level: DiagnosticLevel,
    pub message: String,
}

#[derive(Debug)]
pub struct RuntimeDiagnostics {
    pub api: GraphicsApi,
    pub resources: ResourceStatistics,
    pub submissions: GpuSubmissionStatistics,
    pub entries: Vec<Diagnostic>,
}

impl RuntimeDiagnostics {
    pub fn record(
        &mut self,
        area: DiagnosticArea,
        level: DiagnosticLevel,
        message: impl Into<String>,
    ) {
        self.entries.push(Diagnostic {
            area,
            level,
            message: message.into(),
        });
    }
    pub fn has_errors(&self) -> bool {
        self.entries
            .iter()
            .any(|e| e.level == DiagnosticLevel::Error)
    }
    pub(super) fn collect<B: GraphicsBackend + ?Sized>(
        backend: &B,
        frame_budget: Option<Duration>,
    ) -> Self {
        use DiagnosticArea::*;
        use DiagnosticLevel::*;
        let device = backend.device();
        let mut report = Self {
            api: backend.api(),
            resources: device.resource_statistics(),
            submissions: device.submission_statistics(),
            entries: Vec::new(),
        };
        report.record(
            Configuration,
            Info,
            format!(
                "OS={} arch={} debug_assertions={} markers={} profiling={} capture={:?}",
                std::env::consts::OS,
                std::env::consts::ARCH,
                cfg!(debug_assertions),
                backend.supports_debug_markers(),
                device.profiling_enabled(),
                backend.gpu_capture_status()
            ),
        );
        let stats = backend.statistics();
        report.record(
            Backend,
            Info,
            format!(
                "Submissions={} draws={} dispatches={} blits={}",
                stats.submissions, stats.draws, stats.dispatches, stats.blits
            ),
        );
        report.record(
            Resources,
            Info,
            format!(
                "Live={} deferred={} estimated={} B unmeasured={}",
                report.resources.live_resources,
                report.resources.deferred_resources,
                report.resources.estimated_gpu_bytes,
                report.resources.unmeasured_resources
            ),
        );
        report.check_sync();
        report.performance(device.performance_history(), frame_budget);
        report
    }
    fn check_sync(&mut self) {
        use DiagnosticArea::Synchronization;
        use DiagnosticLevel::*;
        let s = self.submissions;
        self.record(
            Synchronization,
            Info,
            format!(
                "Submitted={} completed={} pending={} tracked fences={} deferred={}",
                s.last_submission,
                s.completed_submission,
                s.pending_submissions(),
                s.pending_fences,
                s.deferred_resources
            ),
        );
        if s.completed_submission > s.last_submission {
            self.record(
                Synchronization,
                Error,
                "Completion index exceeds submission index",
            );
        }
        if s.deferred_resources != self.resources.deferred_resources {
            self.record(
                Synchronization,
                Warning,
                "Deferred resource counts disagree",
            );
        }
    }
    pub fn check_budget(&mut self, budget: Option<ResourceBudget>) {
        use DiagnosticArea::Resources;
        use DiagnosticLevel::*;
        if let Some(b) = budget {
            self.record(
                Resources,
                Info,
                format!(
                    "Budget={} B remaining={} B",
                    b.limit_bytes,
                    b.remaining(self.resources)
                ),
            );
            if b.is_exceeded(self.resources) {
                self.record(
                    Resources,
                    Warning,
                    format!(
                        "GPU resource budget exceeded by {} B",
                        self.resources.estimated_gpu_bytes - b.limit_bytes
                    ),
                );
            }
        }
    }
    fn performance(&mut self, history: &PerformanceHistory, budget: Option<Duration>) {
        use DiagnosticArea::Performance;
        use DiagnosticLevel::*;
        let stats = history.statistics();
        if history.is_empty() {
            self.record(Performance, Info, "No completed frame samples");
            return;
        }
        self.record(
            Performance,
            Info,
            format!(
                "Samples={} backend frame p95={:?} CPU mean={:?} CPU peak={:?}",
                stats.frame_count(),
                history.percentile_frame_time(95.),
                stats.cpu_time().average_duration(),
                stats.cpu_time().max_duration()
            ),
        );
        if stats.gpu_time().sample_count() > 0 {
            self.record(
                Performance,
                Info,
                format!(
                    "GPU samples={} mean={:?} peak={:?}",
                    stats.gpu_time().sample_count(),
                    stats.gpu_time().average_duration(),
                    stats.gpu_time().max_duration()
                ),
            );
        } else {
            self.record(Performance, Info, "No GPU timing samples");
        }
        if let Some(limit) = budget {
            let count = history.latency_spikes(limit).count();
            self.record(
                Performance,
                if count > 0 { Warning } else { Info },
                format!("{count} backend frames above {limit:?}"),
            );
        }
    }
}
impl Display for RuntimeDiagnostics {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Iron Engine {} | {:?} | runtime diagnostics",
            env!("CARGO_PKG_VERSION"),
            self.api
        )?;
        for e in &self.entries {
            write!(f, "[{:?}] {:?} | ", e.level, e.area)?;
            for (i, line) in e.message.lines().enumerate() {
                if i > 0 {
                    write!(f, "\n    ")?;
                }
                write!(f, "{line}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
