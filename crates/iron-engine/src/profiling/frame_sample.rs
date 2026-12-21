use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub struct FrameSample {
    pub frame_index: u64,
    pub frame_time: Duration,
    pub cpu_time: Duration,
    pub gpu_time: Option<Duration>,
    pub presentation_time: Option<Duration>,
}

impl FrameSample {
    pub fn fps(&self) -> f64 {
        let seconds = self.frame_time.as_secs_f64();

        if seconds == 0.0 { 0.0 } else { seconds.recip() }
    }

    pub fn frame_milliseconds(&self) -> f64 {
        self.frame_time.as_secs_f64() * 1_000.0
    }

    pub fn cpu_milliseconds(&self) -> f64 {
        self.cpu_time.as_secs_f64() * 1_000.0
    }

    pub fn gpu_milliseconds(&self) -> Option<f64> {
        self.gpu_time
            .map(|duration| duration.as_secs_f64() * 1_000.0)
    }
}
