use iron_math::{Matrix4, Quaternion, Transform, Vector3, Vector4};

use super::Projection;

#[derive(Debug, Clone)]
pub struct Camera {
    position: Vector3,
    rotation: Quaternion,
    projection: Projection,
    aspect_ratio: f32,
    view_matrix: Matrix4,
    projection_matrix: Matrix4,
}

impl Default for Camera {
    fn default() -> Self {
        Self::new(Projection::default(), 16.0 / 9.0).expect("Invalid default camera projection")
    }
}

impl Camera {
    pub fn new(projection: Projection, aspect_ratio: f32) -> Option<Self> {
        let projection_matrix = projection.matrix(aspect_ratio)?;

        Some(Self {
            position: Vector3::ZERO,
            rotation: Quaternion::IDENTITY,
            projection,
            aspect_ratio,
            view_matrix: Matrix4::IDENTITY,
            projection_matrix,
        })
    }

    pub fn perspective(fov_y: f32, aspect_ratio: f32, near: f32, far: f32) -> Option<Self> {
        Self::new(Projection::perspective(fov_y, near, far), aspect_ratio)
    }

    pub fn orthographic(height: f32, aspect_ratio: f32, near: f32, far: f32) -> Option<Self> {
        Self::new(Projection::orthographic(height, near, far), aspect_ratio)
    }

    pub fn position(&self) -> Vector3 {
        self.position
    }

    pub fn rotation(&self) -> Quaternion {
        self.rotation
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.aspect_ratio
    }

    pub fn set_position(&mut self, position: Vector3) -> bool {
        self.set_pose(position, self.rotation)
    }

    pub fn set_rotation(&mut self, rotation: Quaternion) -> bool {
        self.set_pose(self.position, rotation)
    }

    pub fn set_pose(&mut self, position: Vector3, rotation: Quaternion) -> bool {
        if !position.is_finite() {
            return false;
        }

        let Some(rotation) = rotation.try_normalized() else {
            return false;
        };

        if self.position == position && self.rotation == rotation {
            return true;
        }

        let transform = Transform {
            position,
            rotation,
            scale: Vector3::ONE,
        };

        let Some(view_matrix) = transform.try_inverse_matrix() else {
            return false;
        };

        self.position = position;
        self.rotation = rotation;
        self.view_matrix = view_matrix;

        true
    }

    pub fn set_projection(&mut self, projection: Projection) -> bool {
        if self.projection == projection {
            return true;
        }

        let Some(matrix) = projection.matrix(self.aspect_ratio) else {
            return false;
        };

        self.projection = projection;
        self.projection_matrix = matrix;

        true
    }

    pub fn set_aspect_ratio(&mut self, aspect_ratio: f32) -> bool {
        if self.aspect_ratio == aspect_ratio {
            return true;
        }

        let Some(matrix) = self.projection.matrix(aspect_ratio) else {
            return false;
        };

        self.aspect_ratio = aspect_ratio;
        self.projection_matrix = matrix;

        true
    }

    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 {
            return false;
        }

        self.set_aspect_ratio(width as f32 / height as f32)
    }

    pub fn translate(&mut self, translation: Vector3) -> bool {
        self.set_position(self.position + translation)
    }

    pub fn translate_local(&mut self, translation: Vector3) -> bool {
        let world_translation = self.rotation.rotate_vector(translation);

        self.translate(world_translation)
    }

    pub fn forward(&self) -> Vector3 {
        self.rotation.rotate_vector(Vector3::FORWARD)
    }

    pub fn backward(&self) -> Vector3 {
        -self.forward()
    }

    pub fn right(&self) -> Vector3 {
        self.rotation.rotate_vector(Vector3::RIGHT)
    }

    pub fn left(&self) -> Vector3 {
        -self.right()
    }

    pub fn up(&self) -> Vector3 {
        self.rotation.rotate_vector(Vector3::UP)
    }

    pub fn down(&self) -> Vector3 {
        -self.up()
    }

    pub fn look_at(&mut self, target: Vector3, up: Vector3) -> bool {
        let mut transform = Transform {
            position: self.position,
            rotation: self.rotation,
            scale: Vector3::ONE,
        };

        if !transform.look_at(target, up) {
            return false;
        }

        self.set_rotation(transform.rotation)
    }

    pub fn view_matrix(&self) -> Matrix4 {
        self.view_matrix
    }

    pub fn projection_matrix(&self) -> Matrix4 {
        self.projection_matrix
    }

    pub fn view_projection_matrix(&self) -> Matrix4 {
        self.projection_matrix * self.view_matrix
    }

    pub fn world_to_ndc(&self, position: Vector3) -> Option<Vector3> {
        let clip = self.view_projection_matrix() * Vector4::from_vector3(position, 1.0);

        clip.perspective_divide()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-5;

    #[test]
    fn default_camera() {
        let camera = Camera::default();

        assert_eq!(camera.position(), Vector3::ZERO);
        assert_eq!(camera.rotation(), Quaternion::IDENTITY);
        assert_eq!(camera.view_matrix(), Matrix4::IDENTITY);
    }

    #[test]
    fn default_directions() {
        let camera = Camera::default();

        assert!(camera.forward().approx_eq(Vector3::FORWARD, EPSILON,));

        assert!(camera.right().approx_eq(Vector3::RIGHT, EPSILON,));

        assert!(camera.up().approx_eq(Vector3::UP, EPSILON,));
    }

    #[test]
    fn set_position() {
        let mut camera = Camera::default();
        let position = Vector3::new(1.0, 2.0, 3.0);

        assert!(camera.set_position(position));
        assert_eq!(camera.position(), position);
    }

    #[test]
    fn invalid_position() {
        let mut camera = Camera::default();

        assert!(!camera.set_position(Vector3::new(f32::NAN, 0.0, 0.0),));

        assert_eq!(camera.position(), Vector3::ZERO);
    }

    #[test]
    fn view_matrix_translation() {
        let mut camera = Camera::default();

        assert!(camera.set_position(Vector3::new(0.0, 0.0, 5.0),));

        let result = camera.view_matrix() * Vector4::from_vector3(Vector3::ZERO, 1.0);

        assert!(
            result
                .xyz()
                .approx_eq(Vector3::new(0.0, 0.0, -5.0), EPSILON,)
        );
    }

    #[test]
    fn translate() {
        let mut camera = Camera::default();

        assert!(camera.translate(Vector3::X));
        assert!(camera.translate(Vector3::Y));

        assert_eq!(camera.position(), Vector3::new(1.0, 1.0, 0.0),);
    }

    #[test]
    fn look_at() {
        let mut camera = Camera::default();

        assert!(camera.set_position(Vector3::new(5.0, 0.0, 0.0),));

        assert!(camera.look_at(Vector3::ZERO, Vector3::UP,));

        assert!(camera.forward().approx_eq(Vector3::NEG_X, EPSILON,));
    }

    #[test]
    fn invalid_look_at() {
        let mut camera = Camera::default();

        assert!(!camera.look_at(Vector3::ZERO, Vector3::UP,));
    }

    #[test]
    fn resize() {
        let mut camera = Camera::default();

        assert!(camera.resize(1920, 1080));

        assert!((camera.aspect_ratio() - 16.0 / 9.0).abs() < EPSILON);
    }

    #[test]
    fn invalid_resize() {
        let mut camera = Camera::default();

        assert!(!camera.resize(1920, 0));
        assert!(!camera.resize(0, 1080));
    }

    #[test]
    fn projection_change() {
        let mut camera = Camera::default();

        assert!(camera.set_projection(Projection::orthographic(10.0, 0.1, 100.0,),));

        assert!(camera.projection().is_orthographic());
    }

    #[test]
    fn view_projection() {
        let camera = Camera::default();

        assert_eq!(
            camera.view_projection_matrix(),
            camera.projection_matrix() * camera.view_matrix(),
        );
    }

    #[test]
    fn world_to_ndc() {
        let camera = Camera::default();

        let result = camera.world_to_ndc(Vector3::new(0.0, 0.0, -5.0)).unwrap();

        assert!(result.x.abs() < EPSILON);
        assert!(result.y.abs() < EPSILON);
        assert!(result.z >= -1.0);
        assert!(result.z <= 1.0);
    }
}
