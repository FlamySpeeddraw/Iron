use crate::input::InputManager;

use super::Camera;

pub trait CameraController {
    fn update(&mut self, camera: &mut Camera, input: &InputManager, delta_time: f32);
}
