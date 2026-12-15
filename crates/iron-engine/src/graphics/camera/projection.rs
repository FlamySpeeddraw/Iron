use iron_math::Matrix4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    Perspective { fov_y: f32, near: f32, far: f32 },
    Orthographic { height: f32, near: f32, far: f32 },
}

impl Default for Projection {
    fn default() -> Self {
        Self::Perspective {
            fov_y: 60.0_f32.to_radians(),
            near: 0.1,
            far: 1000.0,
        }
    }
}

impl Projection {
    pub const fn perspective(fov_y: f32, near: f32, far: f32) -> Self {
        Self::Perspective { fov_y, near, far }
    }

    pub const fn orthographic(height: f32, near: f32, far: f32) -> Self {
        Self::Orthographic { height, near, far }
    }

    pub fn is_perspective(&self) -> bool {
        matches!(self, Self::Perspective { .. })
    }

    pub fn is_orthographic(&self) -> bool {
        matches!(self, Self::Orthographic { .. })
    }

    pub fn near(&self) -> f32 {
        match *self {
            Self::Perspective { near, .. } | Self::Orthographic { near, .. } => near,
        }
    }

    pub fn far(&self) -> f32 {
        match *self {
            Self::Perspective { far, .. } | Self::Orthographic { far, .. } => far,
        }
    }

    pub fn is_valid(&self) -> bool {
        let near = self.near();
        let far = self.far();

        if !near.is_finite() || !far.is_finite() || far <= near {
            return false;
        }

        match *self {
            Self::Perspective { fov_y, .. } => {
                near > 0.0 && fov_y.is_finite() && fov_y > 0.0 && fov_y < std::f32::consts::PI
            }

            Self::Orthographic { height, .. } => height.is_finite() && height > 0.0,
        }
    }

    pub fn matrix(&self, aspect_ratio: f32) -> Option<Matrix4> {
        if !self.is_valid() || !aspect_ratio.is_finite() || aspect_ratio <= 0.0 {
            return None;
        }

        match *self {
            Self::Perspective { fov_y, near, far } => {
                Matrix4::perspective(fov_y, aspect_ratio, near, far)
            }

            Self::Orthographic { height, near, far } => {
                let half_height = height * 0.5;
                let half_width = half_height * aspect_ratio;

                if !half_width.is_finite() || half_width <= 0.0 || half_height <= 0.0 {
                    return None;
                }

                Matrix4::orthographic(
                    -half_width,
                    half_width,
                    -half_height,
                    half_height,
                    near,
                    far,
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_projection() {
        let projection = Projection::default();

        assert!(projection.is_perspective());
        assert!(projection.is_valid());
    }

    #[test]
    fn perspective_projection() {
        let projection = Projection::perspective(60.0_f32.to_radians(), 0.1, 100.0);

        assert!(projection.is_valid());
        assert!(projection.matrix(16.0 / 9.0).is_some());
    }

    #[test]
    fn orthographic_projection() {
        let projection = Projection::orthographic(10.0, 0.1, 100.0);

        assert!(projection.is_orthographic());
        assert!(projection.is_valid());
        assert!(projection.matrix(1.0).is_some());
    }

    #[test]
    fn invalid_fov() {
        let projection = Projection::perspective(0.0, 0.1, 100.0);

        assert!(!projection.is_valid());
    }

    #[test]
    fn invalid_near() {
        let projection = Projection::perspective(1.0, 0.0, 100.0);

        assert!(!projection.is_valid());
    }

    #[test]
    fn invalid_far() {
        let projection = Projection::perspective(1.0, 10.0, 1.0);

        assert!(!projection.is_valid());
    }

    #[test]
    fn invalid_height() {
        let projection = Projection::orthographic(-1.0, 0.1, 100.0);

        assert!(!projection.is_valid());
    }

    #[test]
    fn invalid_aspect_ratio() {
        let projection = Projection::default();

        assert!(projection.matrix(0.0).is_none());
        assert!(projection.matrix(-1.0).is_none());
        assert!(projection.matrix(f32::NAN).is_none());
    }
}
