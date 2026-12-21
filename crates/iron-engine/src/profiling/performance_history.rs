use std::collections::VecDeque;
use std::io::{self, Write};
use std::time::Duration;

use super::{FrameSample, FrameStatistics};

#[derive(Debug)]
pub struct PerformanceHistory {
    capacity: usize,
    samples: VecDeque<FrameSample>,
    gpu_samples: VecDeque<super::GpuSample>,
}

impl Default for PerformanceHistory {
    fn default() -> Self {
        Self::new(600)
    }
}

impl PerformanceHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            gpu_samples: VecDeque::new(),
            samples: VecDeque::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, sample: FrameSample) {
        if self.capacity == 0 {
            return;
        }

        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }

        self.samples.push_back(sample);
    }

    pub(crate) fn record_gpu_sample(&mut self, sample: &super::GpuSample) {
        if self.capacity == 0 {
            return;
        }
        if self.gpu_samples.len() == self.capacity {
            self.gpu_samples.pop_front();
        }
        self.gpu_samples.push_back(sample.clone());
    }

    pub fn gpu_samples(&self) -> impl DoubleEndedIterator<Item = &super::GpuSample> {
        self.gpu_samples.iter()
    }

    pub fn update_gpu_time(&mut self, frame_index: u64, duration: Duration) -> bool {
        let Some(sample) = self
            .samples
            .iter_mut()
            .rev()
            .find(|sample| sample.frame_index == frame_index)
        else {
            return false;
        };

        sample.gpu_time = Some(duration);
        true
    }

    pub fn latest(&self) -> Option<&FrameSample> {
        self.samples.back()
    }

    pub fn samples(&self) -> impl DoubleEndedIterator<Item = &FrameSample> {
        self.samples.iter()
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn statistics(&self) -> FrameStatistics {
        self.recent_statistics(self.samples.len())
    }

    pub fn recent_statistics(&self, count: usize) -> FrameStatistics {
        let mut statistics = FrameStatistics::default();

        for sample in self.samples.iter().rev().take(count) {
            statistics.record(*sample);
        }

        statistics
    }

    pub fn percentile_frame_time(&self, percentile: f64) -> Option<Duration> {
        if self.samples.is_empty()
            || !percentile.is_finite()
            || !(0.0..=100.0).contains(&percentile)
        {
            return None;
        }

        let mut durations: Vec<_> = self
            .samples
            .iter()
            .map(|sample| sample.frame_time)
            .filter(|duration| !duration.is_zero())
            .collect();

        durations.sort_unstable();

        let index = (percentile / 100.0 * durations.len() as f64).ceil() as usize;

        durations.get(index.saturating_sub(1)).copied()
    }

    pub fn latency_spikes(&self, threshold: Duration) -> impl Iterator<Item = &FrameSample> {
        self.samples
            .iter()
            .filter(move |sample| sample.frame_time > threshold)
    }

    pub fn clear(&mut self) {
        self.samples.clear();
        self.gpu_samples.clear();
    }

    pub fn write_csv<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writeln!(
            writer,
            "frame_index,frame_ms,cpu_ms,gpu_ms,presentation_ms,fps"
        )?;

        for sample in &self.samples {
            let gpu = sample
                .gpu_milliseconds()
                .map(|value| format!("{value:.6}"))
                .unwrap_or_default();

            let presentation = sample
                .presentation_time
                .map(|duration| format!("{:.6}", duration.as_secs_f64() * 1_000.0))
                .unwrap_or_default();

            writeln!(
                writer,
                "{},{:.6},{:.6},{},{},{:.6}",
                sample.frame_index,
                sample.frame_milliseconds(),
                sample.cpu_milliseconds(),
                gpu,
                presentation,
                sample.fps(),
            )?;
        }

        Ok(())
    }

    pub fn update_presentation_time(&mut self, frame_index: u64, duration: Duration) -> bool {
        let Some(sample) = self
            .samples
            .iter_mut()
            .rev()
            .find(|sample| sample.frame_index == frame_index)
        else {
            return false;
        };

        sample.presentation_time = Some(duration);

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_recent_samples() {
        let mut history = PerformanceHistory::new(2);

        for index in 0..3 {
            history.push(FrameSample {
                frame_index: index,
                ..Default::default()
            });
        }

        assert_eq!(history.len(), 2);
        assert_eq!(history.samples().next().unwrap().frame_index, 1);
    }

    #[test]
    fn calculates_percentiles() {
        let mut history = PerformanceHistory::new(100);

        for milliseconds in 1..=100 {
            history.push(FrameSample {
                frame_time: Duration::from_millis(milliseconds),
                ..Default::default()
            });
        }

        assert_eq!(
            history.percentile_frame_time(95.0),
            Some(Duration::from_millis(95))
        );
    }

    #[test]
    fn accepts_delayed_gpu_results() {
        let mut history = PerformanceHistory::new(10);

        history.push(FrameSample {
            frame_index: 42,
            ..Default::default()
        });

        assert!(history.update_gpu_time(42, Duration::from_millis(3),));

        assert_eq!(
            history.latest().unwrap().gpu_time,
            Some(Duration::from_millis(3))
        );
    }

    #[test]
    fn first_frame_has_no_previous_interval() {
        let mut history = PerformanceHistory::new(2);
        history.push(FrameSample::default());
        assert_eq!(history.percentile_frame_time(95.0), None);
        history.push(FrameSample {
            frame_index: 1,
            frame_time: Duration::from_millis(10),
            ..Default::default()
        });
        let stats = history.statistics();
        assert_eq!(stats.frame_count(), 2);
        assert_eq!(stats.average_fps(), 100.0);
        assert_eq!(stats.frame_time().sample_count(), 1);
        assert_eq!(
            history.percentile_frame_time(0.0),
            Some(Duration::from_millis(10))
        );
    }

    #[test]
    fn retains_recent_gpu_queries_and_exports_delayed_times() {
        let mut history = PerformanceHistory::new(2);
        history.push(FrameSample {
            frame_index: 7,
            ..Default::default()
        });
        history.push(FrameSample {
            frame_index: 8,
            frame_time: Duration::from_millis(32),
            ..Default::default()
        });
        for i in 0..3 {
            history.record_gpu_sample(&crate::GpuSample::new(
                7,
                format!("pass {i}"),
                Duration::from_millis(i),
            ));
        }
        assert_eq!(history.gpu_samples().count(), 2);
        assert_eq!(
            history.gpu_samples().next().unwrap().name.as_ref(),
            "pass 1"
        );
        assert!(history.update_gpu_time(7, Duration::from_millis(4)));
        assert!(history.update_presentation_time(7, Duration::from_millis(2)));
        assert_eq!(history.latency_spikes(Duration::from_millis(16)).count(), 1);
        assert_eq!(history.recent_statistics(1).gpu_time().sample_count(), 0);
        let mut csv = Vec::new();
        history.write_csv(&mut csv).unwrap();
        assert!(
            String::from_utf8(csv)
                .unwrap()
                .lines()
                .nth(1)
                .unwrap()
                .contains(",4.000000,2.000000,")
        );
        history.clear();
        assert!(history.gpu_samples().next().is_none());
    }

    #[test]
    fn handles_zero_capacity() {
        let mut history = PerformanceHistory::new(0);

        history.push(FrameSample::default());

        assert!(history.is_empty());
    }
}
