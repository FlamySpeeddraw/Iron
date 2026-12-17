use crate::Camera;

#[derive(Debug, Clone)]
pub struct CameraComponent {
    pub camera: Camera,
}

impl CameraComponent {
    pub fn new(camera: Camera) -> Self {
        Self { camera }
    }
}

impl Default for CameraComponent {
    fn default() -> Self {
        Self::new(Camera::default())
    }
}
