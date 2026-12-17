use crate::Vector3;

use super::LightAttenuation;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLight {
    pub position: Vector3,
    pub color: Vector3,
    pub intensity: f32,
    pub attenuation: LightAttenuation,
}

impl PointLight {
    pub const fn new(
        position: Vector3,
        color: Vector3,
        intensity: f32,
        attenuation: LightAttenuation,
    ) -> Self {
        Self {
            position,
            color,
            intensity,
            attenuation,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.position.is_finite()
            && self.color.is_finite()
            && self.color.x >= 0.0
            && self.color.y >= 0.0
            && self.color.z >= 0.0
            && self.intensity.is_finite()
            && self.intensity >= 0.0
            && self.attenuation.is_valid()
    }
}

impl Default for PointLight {
    fn default() -> Self {
        Self::new(
            Vector3::new(0.0, 2.0, 0.0),
            Vector3::ONE,
            1.0,
            LightAttenuation::default(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid() {
        assert!(PointLight::default().is_valid());
    }

    #[test]
    fn negative_color_is_invalid() {
        let light = PointLight {
            color: Vector3::new(-1.0, 1.0, 1.0),
            ..PointLight::default()
        };

        assert!(!light.is_valid());
    }
}
