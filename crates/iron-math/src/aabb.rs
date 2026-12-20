use crate::{Matrix4, Vector3, Vector4};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    min: Vector3,
    max: Vector3,
}

impl Aabb {
    pub fn new(min: Vector3, max: Vector3) -> Option<Self> {
        if !min.is_finite() || !max.is_finite() || min.x > max.x || min.y > max.y || min.z > max.z {
            return None;
        }

        Some(Self { min, max })
    }

    pub fn from_point(point: Vector3) -> Option<Self> {
        Self::new(point, point)
    }

    pub fn from_points(points: impl IntoIterator<Item = Vector3>) -> Option<Self> {
        let mut points = points.into_iter();
        let first = points.next()?;

        let mut bounds = Self::from_point(first)?;

        for point in points {
            bounds = bounds.include_point(point)?;
        }

        Some(bounds)
    }

    pub fn from_center_extents(center: Vector3, extents: Vector3) -> Option<Self> {
        if !center.is_finite()
            || !extents.is_finite()
            || extents.x < 0.0
            || extents.y < 0.0
            || extents.z < 0.0
        {
            return None;
        }

        Self::new(center - extents, center + extents)
    }

    pub const fn min(self) -> Vector3 {
        self.min
    }

    pub const fn max(self) -> Vector3 {
        self.max
    }

    pub fn center(self) -> Vector3 {
        self.min * 0.5 + self.max * 0.5
    }

    pub fn size(self) -> Vector3 {
        self.max - self.min
    }

    pub fn extents(self) -> Vector3 {
        self.max * 0.5 - self.min * 0.5
    }

    pub fn volume(self) -> f32 {
        let size = self.size();

        size.x * size.y * size.z
    }

    pub fn surface_area(self) -> f32 {
        let size = self.size();

        2.0 * (size.x * size.y + size.y * size.z + size.z * size.x)
    }

    pub fn contains_point(self, point: Vector3) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    pub fn contains_aabb(self, other: Self) -> bool {
        self.contains_point(other.min) && self.contains_point(other.max)
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn include_point(self, point: Vector3) -> Option<Self> {
        if !point.is_finite() {
            return None;
        }

        Self::new(self.min.min(point), self.max.max(point))
    }

    pub fn closest_point(self, point: Vector3) -> Vector3 {
        point.max(self.min).min(self.max)
    }

    pub fn corners(self) -> [Vector3; 8] {
        let min = self.min;
        let max = self.max;

        [
            Vector3::new(min.x, min.y, min.z),
            Vector3::new(max.x, min.y, min.z),
            Vector3::new(min.x, max.y, min.z),
            Vector3::new(max.x, max.y, min.z),
            Vector3::new(min.x, min.y, max.z),
            Vector3::new(max.x, min.y, max.z),
            Vector3::new(min.x, max.y, max.z),
            Vector3::new(max.x, max.y, max.z),
        ]
    }

    pub fn transformed(self, matrix: Matrix4) -> Option<Self> {
        if !matrix.is_finite() || matrix.row(3) != Vector4::W {
            return None;
        }

        let center = matrix.transform_point_3d(self.center());
        let extents = self.extents();

        let transformed_extents = matrix.x_axis.xyz().abs() * extents.x
            + matrix.y_axis.xyz().abs() * extents.y
            + matrix.z_axis.xyz().abs() * extents.z;

        Self::from_center_extents(center, transformed_extents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_box() -> Aabb {
        Aabb::new(-Vector3::ONE, Vector3::ONE).unwrap()
    }

    #[test]
    fn construction() {
        let bounds = unit_box();

        assert_eq!(bounds.center(), Vector3::ZERO);
        assert_eq!(bounds.extents(), Vector3::ONE);
        assert_eq!(bounds.volume(), 8.0);
        assert_eq!(bounds.surface_area(), 24.0);
    }

    #[test]
    fn contains_point() {
        let bounds = unit_box();

        assert!(bounds.contains_point(Vector3::ZERO));
        assert!(bounds.contains_point(Vector3::ONE));
        assert!(!bounds.contains_point(Vector3::splat(2.0)));
    }

    #[test]
    fn translation() {
        let bounds = unit_box();
        let translation = Vector3::new(5.0, 2.0, -3.0);

        let result = bounds
            .transformed(Matrix4::from_translation(translation))
            .unwrap();

        assert_eq!(result.center(), translation);
        assert_eq!(result.extents(), Vector3::ONE);
    }

    #[test]
    fn negative_scale() {
        let bounds = unit_box();

        let result = bounds
            .transformed(Matrix4::from_scale(Vector3::new(-2.0, 3.0, 4.0)))
            .unwrap();

        assert_eq!(result.extents(), Vector3::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn rotation() {
        let bounds = unit_box();

        let result = bounds
            .transformed(Matrix4::from_rotation_y(std::f32::consts::FRAC_PI_4))
            .unwrap();

        let expected = Vector3::new(2.0_f32.sqrt(), 1.0, 2.0_f32.sqrt());

        assert!(result.extents().approx_eq(expected, 1e-5));
    }

    #[test]
    fn invalid_bounds() {
        assert!(Aabb::new(Vector3::ONE, Vector3::ZERO).is_none());
    }

    #[test]
    fn empty_points() {
        assert!(Aabb::from_points([]).is_none());
    }
}
