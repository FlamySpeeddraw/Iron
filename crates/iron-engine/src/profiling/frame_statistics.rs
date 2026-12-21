use super::{FrameSample, ProfileStatistics};

#[derive(Debug, Clone, Copy, Default)]
pub struct FrameStatistics {
    frame_time: ProfileStatistics,
    cpu_time: ProfileStatistics,
    gpu_time: ProfileStatistics,
    presentation_time: ProfileStatistics,
}

impl FrameStatistics {
    pub fn record(&mut self, sample: FrameSample) {
        if !sample.frame_time.is_zero() {
            self.frame_time.record(sample.frame_time);
        }
        self.cpu_time.record(sample.cpu_time);

        if let Some(duration) = sample.gpu_time {
            self.gpu_time.record(duration);
        }

        if let Some(duration) = sample.presentation_time {
            self.presentation_time.record(duration);
        }
    }

    pub fn frame_count(&self) -> u64 {
        self.cpu_time.sample_count()
    }

    pub fn average_fps(&self) -> f64 {
        let seconds = self.frame_time.total_duration().as_secs_f64();

        if seconds == 0.0 {
            0.0
        } else {
            self.frame_time.sample_count() as f64 / seconds
        }
    }

    pub const fn frame_time(&self) -> &ProfileStatistics {
        &self.frame_time
    }

    pub const fn cpu_time(&self) -> &ProfileStatistics {
        &self.cpu_time
    }

    pub const fn gpu_time(&self) -> &ProfileStatistics {
        &self.gpu_time
    }

    pub const fn presentation_time(&self) -> &ProfileStatistics {
        &self.presentation_time
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn calculates_average_fps() {
        let mut statistics = FrameStatistics::default();

        statistics.record(FrameSample {
            frame_time: Duration::from_millis(10),
            ..Default::default()
        });

        statistics.record(FrameSample {
            frame_time: Duration::from_millis(30),
            ..Default::default()
        });

        assert!((statistics.average_fps() - 50.0).abs() < 0.0001);
    }

    #[test]
    fn ignores_unavailable_gpu_measurements() {
        let mut statistics = FrameStatistics::default();

        statistics.record(FrameSample::default());

        assert_eq!(statistics.gpu_time().sample_count(), 0);
    }
}
