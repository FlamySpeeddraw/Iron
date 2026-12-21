use std::time::Duration;

#[derive(Debug, Clone)]
pub struct GpuSample {
    pub frame_index: u64,
    pub name: std::sync::Arc<str>,
    pub duration: Duration,
}

impl GpuSample {
    pub fn new(frame_index: u64, name: impl Into<std::sync::Arc<str>>, duration: Duration) -> Self {
        Self {
            frame_index,
            name: name.into(),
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
