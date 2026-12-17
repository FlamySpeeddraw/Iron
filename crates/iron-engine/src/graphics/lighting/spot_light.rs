use std::f32::consts::FRAC_PI_2;

use crate::Vector3;

use super::LightAttenuation;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotLight {
    pub position: Vector3,
    pub direction: Vector3,
    pub color: Vector3,
    pub intensity: f32,
    pub inner_angle: f32,
    pub outer_angle: f32,
    pub attenuation: LightAttenuation,
}

impl SpotLight {
    pub fn is_valid(&self) -> bool {
        self.position.is_finite()
            && self.direction.try_normalized().is_some()
            && self.color.is_finite()
            && self.color.x >= 0.0
            && self.color.y >= 0.0
            && self.color.z >= 0.0
            && self.intensity.is_finite()
            && self.intensity >= 0.0
            && self.inner_angle.is_finite()
            && self.outer_angle.is_finite()
            && self.inner_angle >= 0.0
            && self.outer_angle > self.inner_angle
            && self.outer_angle < FRAC_PI_2
            && self.inner_cutoff() > self.outer_cutoff()
            && self.attenuation.is_valid()
    }

    pub fn normalized_direction(&self) -> Option<Vector3> {
        self.direction.try_normalized()
    }

    pub fn inner_cutoff(&self) -> f32 {
        self.inner_angle.cos()
    }

    pub fn outer_cutoff(&self) -> f32 {
        self.outer_angle.cos()
    }

    pub fn set_angles(&mut self, inner: f32, outer: f32) -> bool {
        if !inner.is_finite()
            || !outer.is_finite()
            || inner < 0.0
            || outer <= inner
            || outer >= FRAC_PI_2
            || inner.cos() <= outer.cos()
        {
            return false;
        }

        self.inner_angle = inner;
        self.outer_angle = outer;

        true
    }
}

impl Default for SpotLight {
    fn default() -> Self {
        Self {
            position: Vector3::ZERO,
            direction: Vector3::FORWARD,
            color: Vector3::ONE,
            intensity: 1.0,
            inner_angle: 12.5_f32.to_radians(),
            outer_angle: 17.5_f32.to_radians(),
            attenuation: LightAttenuation::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid() {
        assert!(SpotLight::default().is_valid());
    }

    #[test]
    fn cutoff_order() {
        let light = SpotLight::default();

        assert!(light.inner_cutoff() > light.outer_cutoff());
    }

    #[test]
    fn invalid_angles() {
        let mut light = SpotLight::default();

        assert!(!light.set_angles(1.0, 0.5));
        assert!(!light.set_angles(-0.5, 1.0));
    }

    #[test]
    fn valid_angles() {
        let mut light = SpotLight::default();

        assert!(light.set_angles(0.2, 0.4));
        assert!(light.is_valid());
    }
}
