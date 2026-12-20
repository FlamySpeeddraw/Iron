use super::ToneMapping;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HdrConfig {
    pub exposure: f32,
    pub gamma: f32,
    pub tone_mapping: ToneMapping,
    pub tone_mapping_enabled: bool,
    pub gamma_correction: bool,
}

impl HdrConfig {
    pub const fn new() -> Self {
        Self {
            exposure: 1.0,
            gamma: 2.2,
            tone_mapping: ToneMapping::Aces,
            tone_mapping_enabled: true,
            gamma_correction: true,
        }
    }

    pub const fn with_exposure(mut self, exposure: f32) -> Self {
        self.exposure = exposure;
        self
    }

    pub const fn with_gamma(mut self, gamma: f32) -> Self {
        self.gamma = gamma;
        self
    }

    pub const fn with_tone_mapping(mut self, tone_mapping: ToneMapping) -> Self {
        self.tone_mapping = tone_mapping;
        self
    }

    pub const fn with_tone_mapping_enabled(mut self, enabled: bool) -> Self {
        self.tone_mapping_enabled = enabled;
        self
    }

    pub const fn with_gamma_correction(mut self, enabled: bool) -> Self {
        self.gamma_correction = enabled;
        self
    }

    pub fn is_valid(&self) -> bool {
        self.exposure.is_finite()
            && self.exposure > 0.0
            && self.gamma.is_finite()
            && self.gamma > 0.0
    }

    pub const fn effective_tone_mapping(&self) -> ToneMapping {
        if self.tone_mapping_enabled {
            self.tone_mapping
        } else {
            ToneMapping::None
        }
    }
}

impl Default for HdrConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let config = HdrConfig::default();

        assert!(config.is_valid());
        assert_eq!(config.exposure, 1.0);
        assert_eq!(config.gamma, 2.2);
        assert_eq!(config.tone_mapping, ToneMapping::Aces);
        assert!(config.tone_mapping_enabled);
        assert!(config.gamma_correction);
    }

    #[test]
    fn invalid_exposure() {
        for exposure in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(!HdrConfig::new().with_exposure(exposure).is_valid());
        }
    }

    #[test]
    fn invalid_gamma() {
        for gamma in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(!HdrConfig::new().with_gamma(gamma).is_valid());
        }
    }

    #[test]
    fn disabled_tone_mapping() {
        let config = HdrConfig::new().with_tone_mapping_enabled(false);

        assert_eq!(config.effective_tone_mapping(), ToneMapping::None);
    }
}
