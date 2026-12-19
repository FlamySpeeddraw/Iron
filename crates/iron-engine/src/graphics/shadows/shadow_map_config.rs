use crate::TextureFormat;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowMapConfig {
    pub resolution: u32,
    pub format: TextureFormat,
    pub extent: f32,
    pub near: f32,
    pub far: f32,
    pub distance: f32,
    pub bias: f32,
    pub normal_bias: f32,
    pub pcf_radius: u32,
}

impl ShadowMapConfig {
    pub fn new(resolution: u32) -> Self {
        Self {
            resolution,
            ..Self::default()
        }
    }

    pub const fn with_resolution(mut self, resolution: u32) -> Self {
        self.resolution = resolution;

        self
    }

    pub const fn with_format(mut self, format: TextureFormat) -> Self {
        self.format = format;

        self
    }

    pub const fn with_extent(mut self, extent: f32) -> Self {
        self.extent = extent;

        self
    }

    pub const fn with_clip_planes(mut self, near: f32, far: f32) -> Self {
        self.near = near;
        self.far = far;

        self
    }

    pub const fn with_distance(mut self, distance: f32) -> Self {
        self.distance = distance;

        self
    }

    pub const fn with_bias(mut self, bias: f32) -> Self {
        self.bias = bias;

        self
    }

    pub const fn with_normal_bias(mut self, normal_bias: f32) -> Self {
        self.normal_bias = normal_bias;

        self
    }

    pub const fn with_pcf_radius(mut self, radius: u32) -> Self {
        self.pcf_radius = radius;

        self
    }

    pub const fn size(self) -> (u32, u32) {
        (self.resolution, self.resolution)
    }

    pub fn texel_size(self) -> f32 {
        if self.resolution == 0 {
            return 0.0;
        }

        1.0 / self.resolution as f32
    }

    pub fn world_texel_size(self) -> f32 {
        self.extent * 2.0 * self.texel_size()
    }

    pub fn data_size(self) -> Option<usize> {
        self.format.data_size(self.resolution, self.resolution)
    }

    pub fn pcf_sample_count(self) -> u64 {
        let diameter = self.pcf_radius.min(4) as u64 * 2 + 1;

        diameter * diameter
    }

    pub fn is_valid(self) -> bool {
        self.resolution > 0
            && self.resolution <= i32::MAX as u32
            && self.format.is_depth()
            && self.extent.is_finite()
            && self.extent > 0.0
            && (self.extent * 2.0).is_finite()
            && self.near.is_finite()
            && self.far.is_finite()
            && self.near > 0.0
            && self.far > self.near
            && self.distance.is_finite()
            && self.distance > self.near
            && self.distance < self.far
            && self.bias.is_finite()
            && self.bias >= 0.0
            && self.normal_bias.is_finite()
            && self.normal_bias >= 0.0
            && self.pcf_radius <= 4
    }
}

impl Default for ShadowMapConfig {
    fn default() -> Self {
        Self {
            resolution: 2048,
            format: TextureFormat::Depth32F,
            extent: 25.0,
            near: 0.1,
            far: 100.0,
            distance: 50.0,
            bias: 0.0005,
            normal_bias: 0.005,
            pcf_radius: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_configuration() {
        let config = ShadowMapConfig::default();

        assert!(config.is_valid());
        assert_eq!(config.resolution, 2048);
        assert_eq!(config.format, TextureFormat::Depth32F);
        assert_eq!(config.pcf_radius, 1);
    }

    #[test]
    fn custom_resolution() {
        let config = ShadowMapConfig::new(4096);

        assert!(config.is_valid());
        assert_eq!(config.size(), (4096, 4096));
    }

    #[test]
    fn reject_zero_resolution() {
        assert!(!ShadowMapConfig::new(0).is_valid());
    }

    #[test]
    fn reject_color_format() {
        let config = ShadowMapConfig::default().with_format(TextureFormat::Rgba8);

        assert!(!config.is_valid());
    }

    #[test]
    fn accept_depth_formats() {
        for format in [
            TextureFormat::Depth16,
            TextureFormat::Depth24,
            TextureFormat::Depth32F,
        ] {
            assert!(ShadowMapConfig::default().with_format(format).is_valid());
        }
    }

    #[test]
    fn reject_invalid_extent() {
        for extent in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(!ShadowMapConfig::default().with_extent(extent).is_valid());
        }
    }

    #[test]
    fn reject_invalid_clip_planes() {
        let config = ShadowMapConfig::default().with_clip_planes(100.0, 10.0);

        assert!(!config.is_valid());
    }

    #[test]
    fn reject_invalid_distance() {
        let config = ShadowMapConfig::default().with_distance(0.0);

        assert!(!config.is_valid());
    }

    #[test]
    fn reject_negative_bias() {
        let config = ShadowMapConfig::default().with_bias(-0.001);

        assert!(!config.is_valid());
    }

    #[test]
    fn reject_invalid_normal_bias() {
        let config = ShadowMapConfig::default().with_normal_bias(f32::NAN);

        assert!(!config.is_valid());
    }

    #[test]
    fn reject_excessive_pcf_radius() {
        let config = ShadowMapConfig::default().with_pcf_radius(5);

        assert!(!config.is_valid());
    }

    #[test]
    fn pcf_sample_counts() {
        for (radius, expected) in [(0, 1), (1, 9), (2, 25), (3, 49), (4, 81)] {
            let config = ShadowMapConfig::default().with_pcf_radius(radius);

            assert_eq!(config.pcf_sample_count(), expected);
        }
    }

    #[test]
    fn texel_size() {
        let config = ShadowMapConfig::new(1024);

        assert_eq!(config.texel_size(), 1.0 / 1024.0);
    }

    #[test]
    fn world_texel_size() {
        let config = ShadowMapConfig::new(1024).with_extent(32.0);

        assert_eq!(config.world_texel_size(), 0.0625);
    }

    #[test]
    fn depth_texture_data_size() {
        let config = ShadowMapConfig::new(2048);

        assert_eq!(config.data_size(), Some(16777216));
    }
}
