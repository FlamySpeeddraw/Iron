use std::time::Duration;

#[derive(Debug, Clone)]
pub struct GpuSample {
    pub frame_index: u64,
    pub name: &'static str,
    pub duration: Duration,
}

impl GpuSample {
    pub const fn new(frame_index: u64, name: &'static str, duration: Duration) -> Self {
        Self {
            frame_index,
            name,
            duration,
        }
    }

    pub fn milliseconds(&self) -> f64 {
        self.duration.as_secs_f64() * 1_000.0
    }

    pub fn microseconds(&self) -> f64 {
        self.duration.as_secs_f64() * 1_000_000.0
    }
}
