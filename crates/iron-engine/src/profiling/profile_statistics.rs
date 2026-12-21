use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub struct ProfileStatistics {
    sample_count: u64,
    total_duration: Duration,
    min_duration: Duration,
    max_duration: Duration,
}

impl ProfileStatistics {
    pub fn record(&mut self, duration: Duration) {
        if self.sample_count == 0 {
            self.min_duration = duration;
            self.max_duration = duration;
        } else {
            self.min_duration = self.min_duration.min(duration);
            self.max_duration = self.max_duration.max(duration);
        }

        self.sample_count = self.sample_count.saturating_add(1);
        self.total_duration = self.total_duration.saturating_add(duration);
    }

    pub const fn sample_count(&self) -> u64 {
        self.sample_count
    }

    pub const fn total_duration(&self) -> Duration {
        self.total_duration
    }

    pub const fn min_duration(&self) -> Duration {
        self.min_duration
    }

    pub const fn max_duration(&self) -> Duration {
        self.max_duration
    }

    pub fn average_duration(&self) -> Duration {
        if self.sample_count == 0 {
            return Duration::ZERO;
        }

        Duration::from_secs_f64(self.total_duration.as_secs_f64() / self.sample_count as f64)
    }

    pub fn average_milliseconds(&self) -> f64 {
        self.average_duration().as_secs_f64() * 1_000.0
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_statistics() {
        let statistics = ProfileStatistics::default();

        assert_eq!(statistics.sample_count(), 0);
        assert_eq!(statistics.average_duration(), Duration::ZERO);
    }

    #[test]
    fn aggregates_samples() {
        let mut statistics = ProfileStatistics::default();

        statistics.record(Duration::from_millis(2));
        statistics.record(Duration::from_millis(4));
        statistics.record(Duration::from_millis(6));

        assert_eq!(statistics.sample_count(), 3);
        assert_eq!(statistics.total_duration(), Duration::from_millis(12));
        assert_eq!(statistics.min_duration(), Duration::from_millis(2));
        assert_eq!(statistics.max_duration(), Duration::from_millis(6));
        assert_eq!(statistics.average_duration(), Duration::from_millis(4));
    }

    #[test]
    fn resets_statistics() {
        let mut statistics = ProfileStatistics::default();

        statistics.record(Duration::from_millis(5));
        statistics.reset();

        assert_eq!(statistics.sample_count(), 0);
        assert_eq!(statistics.total_duration(), Duration::ZERO);
    }
}
