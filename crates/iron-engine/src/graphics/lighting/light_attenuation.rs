#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightAttenuation {
    pub constant: f32,
    pub linear: f32,
    pub quadratic: f32,
}

impl LightAttenuation {
    pub const NONE: Self = Self::new(1.0, 0.0, 0.0);

    pub const fn new(constant: f32, linear: f32, quadratic: f32) -> Self {
        Self {
            constant,
            linear,
            quadratic,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.constant.is_finite()
            && self.linear.is_finite()
            && self.quadratic.is_finite()
            && self.constant > 0.0
            && self.linear >= 0.0
            && self.quadratic >= 0.0
    }

    pub fn factor(&self, distance: f32) -> Option<f32> {
        if !self.is_valid() || !distance.is_finite() || distance < 0.0 {
            return None;
        }

        let denominator =
            self.constant + self.linear * distance + self.quadratic * distance * distance;

        Some(1.0 / denominator)
    }
}

impl Default for LightAttenuation {
    fn default() -> Self {
        Self::new(1.0, 0.09, 0.032)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid() {
        assert!(LightAttenuation::default().is_valid());
    }

    #[test]
    fn no_attenuation() {
        assert_eq!(LightAttenuation::NONE.factor(100.0), Some(1.0),);
    }

    #[test]
    fn attenuation_decreases_with_distance() {
        let attenuation = LightAttenuation::default();

        assert!(attenuation.factor(10.0).unwrap() < attenuation.factor(1.0).unwrap());
    }

    #[test]
    fn invalid_distance() {
        assert_eq!(LightAttenuation::default().factor(-1.0), None,);
    }

    #[test]
    fn invalid_coefficients() {
        assert!(!LightAttenuation::new(0.0, 0.0, 0.0).is_valid());
        assert!(!LightAttenuation::new(1.0, -1.0, 0.0).is_valid());
    }
}
