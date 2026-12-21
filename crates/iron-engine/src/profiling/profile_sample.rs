use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ProfileSample {
    pub name: &'static str,
    pub duration: Duration,
}

impl ProfileSample {
    pub const fn new(name: &'static str, duration: Duration) -> Self {
        Self { name, duration }
    }

    pub fn milliseconds(&self) -> f64 {
        self.duration.as_secs_f64() * 1_000.0
    }

    pub fn microseconds(&self) -> f64 {
        self.duration.as_secs_f64() * 1_000_000.0
    }
}
