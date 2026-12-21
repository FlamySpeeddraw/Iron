#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResourcePerformanceMetrics {
    pub memory: crate::ResourceStatistics,
    pub pool_allocations: usize,
    pub pool_reuses: usize,
    pub submission_time: std::time::Duration,
    pub async_transfer_time: std::time::Duration,
    pub async_uploaded_bytes: u64,
    pub readback_bytes: u64,
    pub readback_time: std::time::Duration,
    resources_created: u64,
    resources_destroyed: u64,
    buffer_uploads: u64,
    texture_uploads: u64,
    buffer_uploaded_bytes: u64,
    texture_uploaded_bytes: u64,
}

impl ResourcePerformanceMetrics {
    pub(crate) fn record_transfer_time(&mut self, duration: std::time::Duration) {
        self.submission_time = self.submission_time.saturating_add(duration);
    }

    pub(crate) fn record_async_transfer(&mut self, bytes: u64, duration: std::time::Duration) {
        self.async_transfer_time = self.async_transfer_time.saturating_add(duration);
        self.async_uploaded_bytes = self.async_uploaded_bytes.saturating_add(bytes);
    }

    pub fn estimated_upload_bytes_per_second(&self) -> Option<f64> {
        let duration = self
            .submission_time
            .saturating_add(self.async_transfer_time);
        (!duration.is_zero()).then(|| self.total_uploaded_bytes() as f64 / duration.as_secs_f64())
    }

    pub fn record_creation(&mut self) {
        self.resources_created = self.resources_created.saturating_add(1);
    }

    pub fn record_destruction(&mut self) {
        self.resources_destroyed = self.resources_destroyed.saturating_add(1);
    }

    pub fn record_buffer_upload(&mut self, bytes: u64) {
        self.buffer_uploads = self.buffer_uploads.saturating_add(1);

        self.buffer_uploaded_bytes = self.buffer_uploaded_bytes.saturating_add(bytes);
    }

    pub fn record_texture_upload(&mut self, bytes: u64) {
        self.texture_uploads = self.texture_uploads.saturating_add(1);

        self.texture_uploaded_bytes = self.texture_uploaded_bytes.saturating_add(bytes);
    }

    pub const fn resources_created(&self) -> u64 {
        self.resources_created
    }

    pub const fn resources_destroyed(&self) -> u64 {
        self.resources_destroyed
    }

    pub const fn buffer_uploads(&self) -> u64 {
        self.buffer_uploads
    }

    pub const fn texture_uploads(&self) -> u64 {
        self.texture_uploads
    }

    pub const fn buffer_uploaded_bytes(&self) -> u64 {
        self.buffer_uploaded_bytes
    }

    pub const fn texture_uploaded_bytes(&self) -> u64 {
        self.texture_uploaded_bytes
    }

    pub const fn total_uploaded_bytes(&self) -> u64 {
        self.buffer_uploaded_bytes
            .saturating_add(self.texture_uploaded_bytes)
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_throughput_without_counting_async_bytes_twice() {
        let mut metrics = ResourcePerformanceMetrics::default();
        assert_eq!(metrics.estimated_upload_bytes_per_second(), None);
        metrics.record_buffer_upload(128);
        metrics.record_transfer_time(std::time::Duration::from_millis(250));
        metrics.record_texture_upload(384);
        metrics.record_async_transfer(384, std::time::Duration::from_millis(750));
        assert_eq!(metrics.estimated_upload_bytes_per_second(), Some(512.0));
    }

    #[test]
    fn records_resource_activity() {
        let mut metrics = ResourcePerformanceMetrics::default();

        metrics.record_creation();
        metrics.record_creation();
        metrics.record_destruction();

        assert_eq!(metrics.resources_created(), 2);
        assert_eq!(metrics.resources_destroyed(), 1);
    }

    #[test]
    fn records_uploaded_bytes() {
        let mut metrics = ResourcePerformanceMetrics::default();

        metrics.record_buffer_upload(1024);
        metrics.record_texture_upload(4096);

        assert_eq!(metrics.buffer_uploads(), 1);
        assert_eq!(metrics.texture_uploads(), 1);
        assert_eq!(metrics.total_uploaded_bytes(), 5120);
    }

    #[test]
    fn resets_metrics() {
        let mut metrics = ResourcePerformanceMetrics::default();

        metrics.record_creation();
        metrics.record_buffer_upload(1024);
        metrics.reset();

        assert_eq!(metrics, ResourcePerformanceMetrics::default());
    }
}
