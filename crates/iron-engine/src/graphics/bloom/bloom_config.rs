#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BloomConfig {
    pub enabled: bool,
    pub threshold: f32,
    pub soft_knee: f32,
    pub intensity: f32,
    pub radius: f32,
    pub iterations: u32,
    pub downsample_factor: u32,
}

impl BloomConfig {
    pub const MAX_ITERATIONS: u32 = 32;

    pub const fn new() -> Self {
        Self {
            enabled: true,
            threshold: 1.0,
            soft_knee: 0.5,
            intensity: 0.15,
            radius: 1.0,
            iterations: 5,
            downsample_factor: 2,
        }
    }

    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub const fn with_threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold;
        self
    }

    pub const fn with_soft_knee(mut self, soft_knee: f32) -> Self {
        self.soft_knee = soft_knee;
        self
    }

    pub const fn with_intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity;
        self
    }

    pub const fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub const fn with_iterations(mut self, iterations: u32) -> Self {
        self.iterations = iterations;
        self
    }

    pub const fn with_downsample_factor(mut self, factor: u32) -> Self {
        self.downsample_factor = factor;
        self
    }

    pub fn is_valid(&self) -> bool {
        self.threshold.is_finite()
            && self.threshold >= 0.0
            && self.soft_knee.is_finite()
            && (0.0..=1.0).contains(&self.soft_knee)
            && self.intensity.is_finite()
            && self.intensity >= 0.0
            && self.radius.is_finite()
            && self.radius > 0.0
            && self.iterations > 0
            && self.iterations <= Self::MAX_ITERATIONS
            && matches!(self.downsample_factor, 1 | 2 | 4 | 8)
    }

    pub fn downsampled_size(&self, width: u32, height: u32) -> (u32, u32) {
        let factor = self.downsample_factor.max(1);

        (
            width.div_ceil(factor).max(1),
            height.div_ceil(factor).max(1),
        )
    }
}

impl Default for BloomConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        assert!(BloomConfig::default().is_valid());
    }

    #[test]
    fn invalid_threshold() {
        assert!(!BloomConfig::new().with_threshold(-1.0).is_valid());
    }

    #[test]
    fn invalid_intensity() {
        assert!(!BloomConfig::new().with_intensity(f32::NAN).is_valid());
    }

    #[test]
    fn invalid_iterations() {
        assert!(!BloomConfig::new().with_iterations(0).is_valid());

        assert!(!BloomConfig::new().with_iterations(33).is_valid());
    }

    #[test]
    fn invalid_downsample_factor() {
        assert!(!BloomConfig::new().with_downsample_factor(0).is_valid());

        assert!(!BloomConfig::new().with_downsample_factor(3).is_valid());
    }

    #[test]
    fn downsampled_resolution() {
        let config = BloomConfig::default();

        assert_eq!(config.downsampled_size(1920, 1080), (960, 540),);
    }

    #[test]
    fn odd_resolution() {
        let config = BloomConfig::default();

        assert_eq!(config.downsampled_size(1921, 1081), (961, 541),);
    }

    #[test]
    fn minimum_resolution() {
        assert_eq!(BloomConfig::default().downsampled_size(1, 1), (1, 1),);
    }
}
