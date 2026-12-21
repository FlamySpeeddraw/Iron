use std::collections::HashMap;

use super::{GpuSample, ProfileStatistics};

#[derive(Debug, Default)]
pub struct GpuProfilerStatistics {
    sections: HashMap<std::sync::Arc<str>, ProfileStatistics>,
    resolved_samples: u64,
    dropped_samples: u64,
}

impl GpuProfilerStatistics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, sample: &GpuSample) {
        self.sections
            .entry(sample.name.clone())
            .or_default()
            .record(sample.duration);

        self.resolved_samples = self.resolved_samples.saturating_add(1);
    }

    pub fn record_dropped_sample(&mut self) {
        self.dropped_samples = self.dropped_samples.saturating_add(1);
    }

    pub fn statistics(&self, name: &str) -> Option<&ProfileStatistics> {
        self.sections.get(name)
    }

    pub fn sections(&self) -> impl Iterator<Item = (&str, &ProfileStatistics)> {
        self.sections
            .iter()
            .map(|(name, statistics)| (name.as_ref(), statistics))
    }

    pub const fn resolved_samples(&self) -> u64 {
        self.resolved_samples
    }

    pub const fn dropped_samples(&self) -> u64 {
        self.dropped_samples
    }

    pub fn most_expensive_pass(&self) -> Option<(&str, &ProfileStatistics)> {
        self.sections()
            .filter(|(name, stats)| *name != "frame" && stats.sample_count() > 0)
            .max_by_key(|(_, stats)| stats.average_duration())
    }

    pub fn reset(&mut self) {
        for statistics in self.sections.values_mut() {
            statistics.reset();
        }

        self.resolved_samples = 0;
        self.dropped_samples = 0;
    }

    pub fn clear(&mut self) {
        self.sections.clear();
        self.resolved_samples = 0;
        self.dropped_samples = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn aggregates_gpu_samples() {
        let mut statistics = GpuProfilerStatistics::new();

        statistics.record(&GpuSample::new(0, "render", Duration::from_millis(2)));

        statistics.record(&GpuSample::new(1, "render", Duration::from_millis(4)));

        assert_eq!(statistics.resolved_samples(), 2);

        assert_eq!(
            statistics.statistics("render").unwrap().average_duration(),
            Duration::from_millis(3)
        );
    }

    #[test]
    fn ranks_dynamic_passes_by_mean_excluding_frame() {
        let mut stats = GpuProfilerStatistics::new();
        for (name, ms) in [("frame", 20), ("blur", 9), ("blur", 1), ("compose", 6)] {
            stats.record(&GpuSample::new(
                0,
                name.to_owned(),
                Duration::from_millis(ms),
            ));
        }
        assert_eq!(stats.most_expensive_pass().unwrap().0, "compose");
        stats.reset();
        assert!(stats.most_expensive_pass().is_none());
    }

    #[test]
    fn counts_dropped_samples() {
        let mut statistics = GpuProfilerStatistics::new();

        statistics.record_dropped_sample();

        assert_eq!(statistics.dropped_samples(), 1);
    }
}
