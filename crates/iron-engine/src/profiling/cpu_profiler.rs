use std::collections::HashMap;
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use super::{ProfileSample, ProfileScope, ProfileStatistics};

#[derive(Debug)]
struct CpuProfilerInner {
    enabled: AtomicBool,
    statistics: Mutex<HashMap<String, ProfileStatistics>>,
}

#[derive(Debug, Clone)]
pub struct CpuProfiler {
    inner: Arc<CpuProfilerInner>,
}

impl Default for CpuProfiler {
    fn default() -> Self {
        Self::new()
    }
}

impl CpuProfiler {
    pub fn new() -> Self {
        Self::with_capacity(64)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: Arc::new(CpuProfilerInner {
                enabled: AtomicBool::new(true),
                statistics: Mutex::new(HashMap::with_capacity(capacity)),
            }),
        }
    }

    pub fn enabled(&self) -> bool {
        self.inner.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.inner.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn scope(&self, name: &str) -> ProfileScope {
        ProfileScope::new(self, name)
    }

    pub fn measure<F, R>(&self, name: &str, operation: F) -> R
    where
        F: FnOnce() -> R,
    {
        let _scope = self.scope(name);
        operation()
    }

    pub fn record(&self, sample: ProfileSample) {
        if self.enabled() {
            self.record_duration(sample.name, sample.duration);
        }
    }

    pub(crate) fn identity(&self) -> usize {
        Arc::as_ptr(&self.inner) as usize
    }

    pub(crate) fn record_duration(&self, name: &str, duration: Duration) {
        let mut statistics = self.lock_statistics();

        if let Some(section) = statistics.get_mut(name) {
            section.record(duration);
        } else {
            let mut section = ProfileStatistics::default();
            section.record(duration);
            statistics.insert(name.to_owned(), section);
        }
    }

    pub fn statistics(&self, name: &str) -> Option<ProfileStatistics> {
        self.lock_statistics().get(name).copied()
    }

    pub fn sections(&self) -> HashMap<String, ProfileStatistics> {
        self.lock_statistics().clone()
    }

    pub fn section_count(&self) -> usize {
        self.lock_statistics().len()
    }

    pub fn reset(&self) {
        for statistics in self.lock_statistics().values_mut() {
            statistics.reset();
        }
    }

    pub fn clear(&self) {
        self.lock_statistics().clear();
    }

    fn lock_statistics(&self) -> MutexGuard<'_, HashMap<String, ProfileStatistics>> {
        self.inner
            .statistics
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_operation() {
        let profiler = CpuProfiler::new();

        assert_eq!(profiler.measure("operation", || 42), 42);

        assert_eq!(profiler.statistics("operation").unwrap().sample_count(), 1);
    }

    #[test]
    fn disabled_profiler_records_nothing() {
        let profiler = CpuProfiler::new();
        profiler.set_enabled(false);

        profiler.measure("operation", || ());

        assert_eq!(profiler.section_count(), 0);
    }

    #[test]
    fn aggregates_multiple_threads() {
        let profiler = CpuProfiler::new();

        std::thread::scope(|scope| {
            for _ in 0..4 {
                let profiler = profiler.clone();

                scope.spawn(move || {
                    for _ in 0..100 {
                        profiler.measure("worker", || ());
                    }
                });
            }
        });

        assert_eq!(profiler.statistics("worker").unwrap().sample_count(), 400);
    }

    #[test]
    fn records_nested_sections() {
        let profiler = CpuProfiler::new();

        {
            let _frame = profiler.scope("frame");
            let _render = profiler.scope("render");
        }

        assert!(profiler.statistics("frame").is_some());
        assert!(profiler.statistics("frame/render").is_some());
    }
}
