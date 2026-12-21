#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum RenderResourceSize {
    Absolute {
        width: u32,
        height: u32,
    },
    Relative {
        width_scale: f32,
        height_scale: f32,
    },
    #[default]
    FullResolution,
}

impl RenderResourceSize {
    pub const fn absolute(width: u32, height: u32) -> Self {
        Self::Absolute { width, height }
    }

    pub const fn relative(width_scale: f32, height_scale: f32) -> Self {
        Self::Relative {
            width_scale,
            height_scale,
        }
    }

    pub const fn full_resolution() -> Self {
        Self::FullResolution
    }

    pub const fn half_resolution() -> Self {
        Self::relative(0.5, 0.5)
    }

    pub const fn quarter_resolution() -> Self {
        Self::relative(0.25, 0.25)
    }

    pub const fn is_absolute(self) -> bool {
        matches!(self, Self::Absolute { .. })
    }

    pub const fn is_relative(self) -> bool {
        matches!(self, Self::Relative { .. } | Self::FullResolution)
    }

    pub fn is_valid(self) -> bool {
        match self {
            Self::Absolute { width, height } => width > 0 && height > 0,

            Self::Relative {
                width_scale,
                height_scale,
            } => {
                width_scale.is_finite()
                    && height_scale.is_finite()
                    && width_scale > 0.0
                    && height_scale > 0.0
            }

            Self::FullResolution => true,
        }
    }

    pub fn resolve(self, framebuffer_width: u32, framebuffer_height: u32) -> Option<(u32, u32)> {
        if !self.is_valid() {
            return None;
        }

        match self {
            Self::Absolute { width, height } => Some((width, height)),

            Self::Relative {
                width_scale,
                height_scale,
            } => {
                let width = Self::scale_dimension(framebuffer_width, width_scale)?;

                let height = Self::scale_dimension(framebuffer_height, height_scale)?;

                Some((width, height))
            }

            Self::FullResolution => {
                if framebuffer_width == 0 || framebuffer_height == 0 {
                    return None;
                }

                Some((framebuffer_width, framebuffer_height))
            }
        }
    }

    fn scale_dimension(dimension: u32, scale: f32) -> Option<u32> {
        if dimension == 0 {
            return None;
        }

        let scaled = (f64::from(dimension) * f64::from(scale)).ceil();

        if scaled > f64::from(u32::MAX) {
            return None;
        }

        Some((scaled as u32).max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute_size() {
        let size = RenderResourceSize::absolute(2048, 2048);

        assert_eq!(size.resolve(1920, 1080), Some((2048, 2048)));
    }

    #[test]
    fn full_resolution() {
        let size = RenderResourceSize::full_resolution();

        assert_eq!(size.resolve(1920, 1080), Some((1920, 1080)));
    }

    #[test]
    fn half_resolution() {
        let size = RenderResourceSize::half_resolution();

        assert_eq!(size.resolve(1920, 1080), Some((960, 540)));
    }

    #[test]
    fn quarter_resolution() {
        let size = RenderResourceSize::quarter_resolution();

        assert_eq!(size.resolve(1920, 1080), Some((480, 270)));
    }

    #[test]
    fn odd_dimensions() {
        let size = RenderResourceSize::half_resolution();

        assert_eq!(size.resolve(1921, 1081), Some((961, 541)));
    }

    #[test]
    fn minimum_dimensions() {
        let size = RenderResourceSize::quarter_resolution();

        assert_eq!(size.resolve(1, 1), Some((1, 1)));
    }

    #[test]
    fn invalid_absolute_size() {
        assert!(!RenderResourceSize::absolute(0, 1080).is_valid());
    }

    #[test]
    fn invalid_relative_size() {
        assert!(!RenderResourceSize::relative(-1.0, 1.0).is_valid());
        assert!(!RenderResourceSize::relative(f32::NAN, 1.0).is_valid());
        assert!(!RenderResourceSize::relative(f32::INFINITY, 1.0).is_valid());
    }

    #[test]
    fn zero_framebuffer_size() {
        let size = RenderResourceSize::full_resolution();

        assert_eq!(size.resolve(0, 1080), None);
        assert_eq!(size.resolve(1920, 0), None);
    }

    #[test]
    fn dimension_overflow() {
        let size = RenderResourceSize::relative(2.0, 2.0);

        assert_eq!(size.resolve(u32::MAX, u32::MAX), None);
    }
}
