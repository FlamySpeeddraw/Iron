use crate::{Aabb, BoundingSphere, Intersection, Matrix4, Plane, Vector3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
    planes: [Plane; 6],
}

impl Frustum {
    pub const PLANE_COUNT: usize = 6;
    pub const EPSILON: f32 = 1e-5;

    pub fn from_view_projection(matrix: Matrix4) -> Option<Self> {
        if !matrix.is_finite() {
            return None;
        }

        let x = matrix.row(0);
        let y = matrix.row(1);
        let z = matrix.row(2);
        let w = matrix.row(3);

        Some(Self {
            planes: [
                Plane::from_coefficients(w + x)?,
                Plane::from_coefficients(w - x)?,
                Plane::from_coefficients(w + y)?,
                Plane::from_coefficients(w - y)?,
                Plane::from_coefficients(w + z)?,
                Plane::from_coefficients(w - z)?,
            ],
        })
    }

    pub const fn planes(&self) -> &[Plane; 6] {
        &self.planes
    }

    pub const fn left(&self) -> Plane {
        self.planes[0]
    }

    pub const fn right(&self) -> Plane {
        self.planes[1]
    }

    pub const fn bottom(&self) -> Plane {
        self.planes[2]
    }

    pub const fn top(&self) -> Plane {
        self.planes[3]
    }

    pub const fn near(&self) -> Plane {
        self.planes[4]
    }

    pub const fn far(&self) -> Plane {
        self.planes[5]
    }

    pub fn contains_point(&self, point: Vector3) -> bool {
        point.is_finite()
            && self
                .planes
                .iter()
                .all(|plane| plane.signed_distance(point) >= -Self::EPSILON)
    }

    pub fn classify_aabb(&self, bounds: Aabb) -> Intersection {
        let center = bounds.center();
        let extents = bounds.extents();

        let mut result = Intersection::Inside;

        for plane in &self.planes {
            let distance = plane.signed_distance(center);
            let radius = plane.normal().abs().dot(extents);

            if !distance.is_finite() || !radius.is_finite() {
                result = Intersection::Intersecting;

                continue;
            }

            if distance + radius < -Self::EPSILON {
                return Intersection::Outside;
            }

            if distance - radius <= Self::EPSILON {
                result = Intersection::Intersecting;
            }
        }

        result
    }

    pub fn classify_sphere(&self, sphere: BoundingSphere) -> Intersection {
        let mut result = Intersection::Inside;

        for plane in &self.planes {
            let distance = plane.signed_distance(sphere.center());

            if !distance.is_finite() {
                result = Intersection::Intersecting;

                continue;
            }

            if distance + sphere.radius() < -Self::EPSILON {
                return Intersection::Outside;
            }

            if distance - sphere.radius() <= Self::EPSILON {
                result = Intersection::Intersecting;
            }
        }

        result
    }

    pub fn intersects_aabb(&self, bounds: Aabb) -> bool {
        self.classify_aabb(bounds).is_visible()
    }

    pub fn intersects_sphere(&self, sphere: BoundingSphere) -> bool {
        self.classify_sphere(sphere).is_visible()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frustum() -> Frustum {
        Frustum::from_view_projection(Matrix4::IDENTITY).unwrap()
    }

    #[test]
    fn contains_point() {
        let frustum = frustum();

        assert!(frustum.contains_point(Vector3::ZERO));
        assert!(!frustum.contains_point(Vector3::X * 2.0));
    }

    #[test]
    fn inside_aabb() {
        let bounds = Aabb::new(Vector3::splat(-0.5), Vector3::splat(0.5)).unwrap();

        assert_eq!(frustum().classify_aabb(bounds), Intersection::Inside);
    }

    #[test]
    fn outside_aabb() {
        let bounds = Aabb::new(Vector3::splat(2.0), Vector3::splat(3.0)).unwrap();

        assert_eq!(frustum().classify_aabb(bounds), Intersection::Outside);
    }

    #[test]
    fn intersecting_aabb() {
        let bounds = Aabb::new(Vector3::ZERO, Vector3::splat(2.0)).unwrap();

        assert_eq!(frustum().classify_aabb(bounds), Intersection::Intersecting,);
    }

    #[test]
    fn inside_sphere() {
        let sphere = BoundingSphere::new(Vector3::ZERO, 0.5).unwrap();

        assert_eq!(frustum().classify_sphere(sphere), Intersection::Inside);
    }

    #[test]
    fn outside_sphere() {
        let sphere = BoundingSphere::new(Vector3::X * 3.0, 0.5).unwrap();

        assert_eq!(frustum().classify_sphere(sphere), Intersection::Outside);
    }

    #[test]
    fn perspective_frustum() {
        let projection =
            Matrix4::perspective(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 100.0).unwrap();

        let frustum = Frustum::from_view_projection(projection).unwrap();

        assert!(frustum.contains_point(Vector3::new(0.0, 0.0, -5.0)));
        assert!(!frustum.contains_point(Vector3::new(0.0, 0.0, 5.0)));
        assert!(!frustum.contains_point(Vector3::new(0.0, 0.0, -200.0)));
        assert!(!frustum.contains_point(Vector3::ZERO));
    }

    #[test]
    fn invalid_matrix() {
        assert!(Frustum::from_view_projection(Matrix4::ZERO).is_none());
    }
}
