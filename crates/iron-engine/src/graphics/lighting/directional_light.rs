use crate::Vector3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionalLight {
    pub direction: Vector3,
    pub color: Vector3,
    pub intensity: f32,
}

impl DirectionalLight {
    pub const fn new(direction: Vector3, color: Vector3, intensity: f32) -> Self {
        Self {
            direction,
            color,
            intensity,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.direction.try_normalized().is_some()
            && self.color.is_finite()
            && self.color.x >= 0.0
            && self.color.y >= 0.0
            && self.color.z >= 0.0
            && self.intensity.is_finite()
            && self.intensity >= 0.0
    }

    pub fn normalized_direction(&self) -> Option<Vector3> {
        self.direction.try_normalized()
    }
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self::new(
            Vector3::new(-0.5, -1.0, -0.3).normalized(),
            Vector3::ONE,
            1.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid() {
        assert!(DirectionalLight::default().is_valid());
    }

    #[test]
    fn zero_direction_is_invalid() {
        let light = DirectionalLight {
            direction: Vector3::ZERO,
            ..DirectionalLight::default()
        };

        assert!(!light.is_valid());
    }

    #[test]
    fn negative_intensity_is_invalid() {
        let light = DirectionalLight {
            intensity: -1.0,
            ..DirectionalLight::default()
        };

        assert!(!light.is_valid());
    }
}
