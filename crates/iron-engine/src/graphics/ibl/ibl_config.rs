#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IblConfig {
    pub environment_size: u32,
    pub irradiance_size: u32,
    pub prefilter_size: u32,
    pub brdf_size: u32,
}

impl IblConfig {
    pub const fn new(
        environment_size: u32,
        irradiance_size: u32,
        prefilter_size: u32,
        brdf_size: u32,
    ) -> Self {
        Self {
            environment_size,
            irradiance_size,
            prefilter_size,
            brdf_size,
        }
    }

    pub const fn low() -> Self {
        Self::new(256, 16, 64, 128)
    }

    pub const fn medium() -> Self {
        Self::new(512, 32, 128, 256)
    }

    pub const fn high() -> Self {
        Self::new(1024, 64, 256, 512)
    }

    pub const fn prefilter_mip_levels(&self) -> u32 {
        u32::BITS - self.prefilter_size.leading_zeros()
    }

    pub const fn is_valid(&self) -> bool {
        self.environment_size.is_power_of_two()
            && self.irradiance_size.is_power_of_two()
            && self.prefilter_size.is_power_of_two()
            && self.brdf_size.is_power_of_two()
            && self.prefilter_size >= 2
            && self.irradiance_size <= self.environment_size
            && self.prefilter_size <= self.environment_size
    }
}

impl Default for IblConfig {
    fn default() -> Self {
        Self::medium()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        assert!(IblConfig::default().is_valid());
    }

    #[test]
    fn quality_presets() {
        assert!(IblConfig::low().is_valid());
        assert!(IblConfig::medium().is_valid());
        assert!(IblConfig::high().is_valid());
    }

    #[test]
    fn reject_zero_resolution() {
        assert!(!IblConfig::new(0, 32, 128, 256).is_valid());
    }

    #[test]
    fn reject_non_power_of_two() {
        assert!(!IblConfig::new(500, 32, 128, 256).is_valid());
    }

    #[test]
    fn prefilter_levels() {
        assert_eq!(IblConfig::medium().prefilter_mip_levels(), 8,);
    }
}
