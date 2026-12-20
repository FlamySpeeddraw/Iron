use crate::{Vector3, Vector4};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    normal: Vector3,
    distance: f32,
}

impl Plane {
    pub fn new(normal: Vector3, distance: f32) -> Option<Self> {
        if !normal.is_finite() || !distance.is_finite() {
            return None;
        }

        let scale = normal.x.abs().max(normal.y.abs()).max(normal.z.abs());

        if scale == 0.0 {
            return None;
        }

        let scaled = normal / scale;
        let length = scaled.length();

        let normal = scaled / length;
        let distance = (distance / scale) / length;

        if !distance.is_finite() {
            return None;
        }

        Some(Self { normal, distance })
    }

    pub fn from_coefficients(coefficients: Vector4) -> Option<Self> {
        Self::new(coefficients.xyz(), coefficients.w)
    }

    pub fn from_point_normal(point: Vector3, normal: Vector3) -> Option<Self> {
        if !point.is_finite() {
            return None;
        }

        let normal = normal.try_normalized()?;

        Self::new(normal, -normal.dot(point))
    }

    pub fn from_points(a: Vector3, b: Vector3, c: Vector3) -> Option<Self> {
        let normal = (b - a).cross(c - a);

        Self::from_point_normal(a, normal)
    }

    pub const fn normal(self) -> Vector3 {
        self.normal
    }

    pub const fn distance(self) -> f32 {
        self.distance
    }

    pub const fn coefficients(self) -> Vector4 {
        Vector4::from_vector3(self.normal, self.distance)
    }

    pub fn signed_distance(self, point: Vector3) -> f32 {
        self.normal.dot(point) + self.distance
    }

    pub fn project_point(self, point: Vector3) -> Vector3 {
        point - self.normal * self.signed_distance(point)
    }

    pub fn flipped(self) -> Self {
        Self {
            normal: -self.normal,
            distance: -self.distance,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization() {
        let plane = Plane::new(Vector3::Y * 2.0, -4.0).unwrap();

        assert_eq!(plane.normal(), Vector3::Y);
        assert_eq!(plane.distance(), -2.0);
    }

    #[test]
    fn signed_distance() {
        let plane = Plane::new(Vector3::Y, -2.0).unwrap();

        assert_eq!(plane.signed_distance(Vector3::new(0.0, 5.0, 0.0)), 3.0);
        assert_eq!(plane.signed_distance(Vector3::ZERO), -2.0);
    }

    #[test]
    fn projection() {
        let plane = Plane::new(Vector3::Y, -2.0).unwrap();

        assert_eq!(
            plane.project_point(Vector3::new(1.0, 5.0, 3.0)),
            Vector3::new(1.0, 2.0, 3.0),
        );
    }

    #[test]
    fn invalid_normal() {
        assert!(Plane::new(Vector3::ZERO, 0.0).is_none());
    }

    #[test]
    fn invalid_distance() {
        assert!(Plane::new(Vector3::Y, f32::NAN).is_none());
    }
}
