use iron_math::{Aabb, Frustum, Intersection, Matrix4};

use crate::Camera;

#[derive(Debug, Clone, Copy)]
pub struct FrustumCuller {
    frustum: Frustum,
}

impl FrustumCuller {
    pub fn new(camera: &Camera) -> Option<Self> {
        Self::from_view_projection(camera.view_projection_matrix())
    }

    pub fn from_view_projection(matrix: Matrix4) -> Option<Self> {
        Some(Self {
            frustum: Frustum::from_view_projection(matrix)?,
        })
    }

    pub const fn frustum(&self) -> &Frustum {
        &self.frustum
    }

    pub fn classify(&self, bounds: Aabb, world: Matrix4) -> Intersection {
        let Some(world_bounds) = bounds.transformed(world) else {
            return Intersection::Intersecting;
        };

        self.frustum.classify_aabb(world_bounds)
    }

    pub fn is_visible(&self, bounds: Aabb, world: Matrix4) -> bool {
        self.classify(bounds, world).is_visible()
    }

    pub fn is_culled(&self, bounds: Aabb, world: Matrix4) -> bool {
        self.classify(bounds, world).is_outside()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iron_math::Vector3;

    #[test]
    fn visible_model() {
        let culler = FrustumCuller::new(&Camera::default()).unwrap();

        let bounds = Aabb::new(-Vector3::ONE, Vector3::ONE).unwrap();

        let world = Matrix4::from_translation(Vector3::new(0.0, 0.0, -5.0));

        assert!(culler.is_visible(bounds, world));
    }

    #[test]
    fn culled_model() {
        let culler = FrustumCuller::new(&Camera::default()).unwrap();

        let bounds = Aabb::new(-Vector3::ONE, Vector3::ONE).unwrap();

        let world = Matrix4::from_translation(Vector3::new(0.0, 0.0, 5.0));

        assert!(culler.is_culled(bounds, world));
    }
}
