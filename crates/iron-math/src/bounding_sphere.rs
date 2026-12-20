use crate::{Aabb, Vector3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingSphere {
    center: Vector3,
    radius: f32,
}

impl BoundingSphere {
    pub fn new(center: Vector3, radius: f32) -> Option<Self> {
        if !center.is_finite() || !radius.is_finite() || radius < 0.0 {
            return None;
        }

        Some(Self { center, radius })
    }

    pub fn from_aabb(bounds: Aabb) -> Option<Self> {
        Self::new(bounds.center(), bounds.extents().length())
    }

    pub const fn center(self) -> Vector3 {
        self.center
    }

    pub const fn radius(self) -> f32 {
        self.radius
    }

    pub fn diameter(self) -> f32 {
        self.radius * 2.0
    }

    pub fn volume(self) -> f32 {
        4.0 / 3.0 * std::f32::consts::PI * self.radius.powi(3)
    }

    pub fn surface_area(self) -> f32 {
        4.0 * std::f32::consts::PI * self.radius.powi(2)
    }

    pub fn contains_point(self, point: Vector3) -> bool {
        self.center.distance(point) <= self.radius
    }

    pub fn contains_sphere(self, other: Self) -> bool {
        self.center.distance(other.center) + other.radius <= self.radius
    }

    pub fn intersects(self, other: Self) -> bool {
        self.center.distance(other.center) <= self.radius + other.radius
    }

    pub fn intersects_aabb(self, bounds: Aabb) -> bool {
        let closest = bounds.closest_point(self.center);

        self.center.distance(closest) <= self.radius
    }

    pub fn aabb(self) -> Option<Aabb> {
        Aabb::from_center_extents(self.center, Vector3::splat(self.radius))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction() {
        let sphere = BoundingSphere::new(Vector3::ZERO, 2.0).unwrap();

        assert_eq!(sphere.center(), Vector3::ZERO);
        assert_eq!(sphere.radius(), 2.0);
        assert_eq!(sphere.diameter(), 4.0);
    }

    #[test]
    fn contains_point() {
        let sphere = BoundingSphere::new(Vector3::ZERO, 2.0).unwrap();

        assert!(sphere.contains_point(Vector3::X));
        assert!(!sphere.contains_point(Vector3::X * 3.0));
    }

    #[test]
    fn from_aabb() {
        let bounds = Aabb::new(-Vector3::ONE, Vector3::ONE).unwrap();
        let sphere = BoundingSphere::from_aabb(bounds).unwrap();

        assert_eq!(sphere.center(), Vector3::ZERO);
        assert!((sphere.radius() - 3.0_f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn invalid_radius() {
        assert!(BoundingSphere::new(Vector3::ZERO, -1.0).is_none());
    }
}
