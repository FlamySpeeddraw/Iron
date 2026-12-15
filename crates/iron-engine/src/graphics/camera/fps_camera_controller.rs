use iron_math::Vector3;

use crate::input::{InputManager, Key};

use super::{Camera, CameraController};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FpsCameraBindings {
    pub forward: Key,
    pub backward: Key,
    pub left: Key,
    pub right: Key,
    pub up: Key,
    pub down: Key,
    pub sprint: Key,
}

impl Default for FpsCameraBindings {
    fn default() -> Self {
        Self {
            forward: Key::W,
            backward: Key::S,
            left: Key::A,
            right: Key::D,
            up: Key::Space,
            down: Key::LeftControl,
            sprint: Key::LeftShift,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FpsCameraConfig {
    pub movement_speed: f32,
    pub sprint_multiplier: f32,
    pub mouse_sensitivity: f32,
    pub pitch_limit: f32,
    pub invert_y: bool,
    pub bindings: FpsCameraBindings,
}

impl Default for FpsCameraConfig {
    fn default() -> Self {
        Self {
            movement_speed: 3.0,
            sprint_multiplier: 2.5,
            mouse_sensitivity: 0.0025,
            pitch_limit: 89.0_f32.to_radians(),
            invert_y: false,
            bindings: FpsCameraBindings::default(),
        }
    }
}

impl FpsCameraConfig {
    pub fn is_valid(&self) -> bool {
        self.movement_speed.is_finite()
            && self.movement_speed >= 0.0
            && self.sprint_multiplier.is_finite()
            && self.sprint_multiplier >= 1.0
            && self.mouse_sensitivity.is_finite()
            && self.mouse_sensitivity >= 0.0
            && self.pitch_limit.is_finite()
            && self.pitch_limit > 0.0
            && self.pitch_limit < std::f32::consts::FRAC_PI_2
    }
}

#[derive(Debug, Clone)]
pub struct FpsCameraController {
    config: FpsCameraConfig,
    yaw: f32,
    pitch: f32,
    enabled: bool,
}

impl Default for FpsCameraController {
    fn default() -> Self {
        Self::new(FpsCameraConfig::default()).expect("Invalid default FPS camera configuration")
    }
}

impl FpsCameraController {
    pub fn new(config: FpsCameraConfig) -> Option<Self> {
        if !config.is_valid() {
            return None;
        }

        Some(Self {
            config,
            yaw: 0.0,
            pitch: 0.0,
            enabled: true,
        })
    }

    pub fn config(&self) -> FpsCameraConfig {
        self.config
    }

    pub fn set_config(&mut self, config: FpsCameraConfig) -> bool {
        if !config.is_valid() {
            return false;
        }

        self.config = config;

        self.pitch = self.pitch.clamp(-config.pitch_limit, config.pitch_limit);

        true
    }

    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn set_angles(&mut self, yaw: f32, pitch: f32) -> bool {
        if !yaw.is_finite() || !pitch.is_finite() {
            return false;
        }

        self.yaw = yaw.rem_euclid(std::f32::consts::TAU);

        self.pitch = pitch.clamp(-self.config.pitch_limit, self.config.pitch_limit);

        true
    }

    pub fn sync_from_camera(&mut self, camera: &Camera) -> bool {
        let forward = camera.forward();

        let Some(forward) = forward.try_normalized() else {
            return false;
        };

        let yaw = (-forward.x).atan2(-forward.z);
        let pitch = forward.y.clamp(-1.0, 1.0).asin();

        self.set_angles(yaw, pitch)
    }

    pub fn forward(&self) -> Vector3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();

        Vector3::new(-sin_yaw * cos_pitch, sin_pitch, -cos_yaw * cos_pitch)
    }

    pub fn horizontal_forward(&self) -> Vector3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();

        Vector3::new(-sin_yaw, 0.0, -cos_yaw)
    }

    pub fn horizontal_right(&self) -> Vector3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();

        Vector3::new(cos_yaw, 0.0, -sin_yaw)
    }

    fn update_rotation(&mut self, camera: &mut Camera, input: &InputManager) {
        let delta = input.mouse_delta();

        let vertical_sign = if self.config.invert_y { 1.0 } else { -1.0 };

        let yaw = self.yaw - delta.x * self.config.mouse_sensitivity;

        let pitch = self.pitch + delta.y * self.config.mouse_sensitivity * vertical_sign;

        if !self.set_angles(yaw, pitch) {
            return;
        }

        let target = camera.position() + self.forward();

        camera.look_at(target, Vector3::UP);
    }

    fn update_position(&self, camera: &mut Camera, input: &InputManager, delta_time: f32) {
        let bindings = self.config.bindings;

        let mut direction = Vector3::ZERO;

        let forward = self.horizontal_forward();
        let right = self.horizontal_right();

        if input.is_key_down(bindings.forward) {
            direction += forward;
        }

        if input.is_key_down(bindings.backward) {
            direction -= forward;
        }

        if input.is_key_down(bindings.right) {
            direction += right;
        }

        if input.is_key_down(bindings.left) {
            direction -= right;
        }

        if input.is_key_down(bindings.up) {
            direction += Vector3::UP;
        }

        if input.is_key_down(bindings.down) {
            direction -= Vector3::UP;
        }

        let Some(direction) = direction.try_normalized() else {
            return;
        };

        let mut speed = self.config.movement_speed;

        if input.is_key_down(bindings.sprint) {
            speed *= self.config.sprint_multiplier;
        }

        camera.translate(direction * speed * delta_time);
    }
}

impl CameraController for FpsCameraController {
    fn update(&mut self, camera: &mut Camera, input: &InputManager, delta_time: f32) {
        if !self.enabled || !input.is_focused() || !delta_time.is_finite() || delta_time < 0.0 {
            return;
        }

        self.update_rotation(camera, input);

        self.update_position(camera, input, delta_time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iron_math::Vector2;

    const EPSILON: f32 = 1e-5;

    fn focused_input() -> InputManager {
        let mut input = InputManager::new();
        input.process_focus(true);
        input
    }

    #[test]
    fn default_configuration() {
        assert!(FpsCameraConfig::default().is_valid());
    }

    #[test]
    fn invalid_configuration() {
        let config = FpsCameraConfig {
            movement_speed: -1.0,
            ..FpsCameraConfig::default()
        };

        assert!(FpsCameraController::new(config).is_none());
    }

    #[test]
    fn default_forward() {
        let controller = FpsCameraController::default();

        assert!(controller.forward().approx_eq(Vector3::FORWARD, EPSILON,));
    }

    #[test]
    fn default_right() {
        let controller = FpsCameraController::default();

        assert!(
            controller
                .horizontal_right()
                .approx_eq(Vector3::RIGHT, EPSILON,)
        );
    }

    #[test]
    fn yaw_rotation() {
        let mut controller = FpsCameraController::default();

        assert!(controller.set_angles(std::f32::consts::FRAC_PI_2, 0.0,));

        assert!(controller.forward().approx_eq(Vector3::NEG_X, EPSILON,));
    }

    #[test]
    fn pitch_clamping() {
        let mut controller = FpsCameraController::default();

        assert!(controller.set_angles(0.0, 10.0));

        assert_eq!(controller.pitch(), controller.config().pitch_limit,);
    }

    #[test]
    fn forward_movement() {
        let mut camera = Camera::default();
        let mut controller = FpsCameraController::default();
        let mut input = focused_input();

        input.process_key(Key::W as i32, true);

        controller.update(&mut camera, &input, 1.0);

        assert!(
            camera
                .position()
                .approx_eq(Vector3::new(0.0, 0.0, -3.0), EPSILON,)
        );
    }

    #[test]
    fn diagonal_movement() {
        let mut camera = Camera::default();
        let mut controller = FpsCameraController::default();
        let mut input = focused_input();

        input.process_key(Key::W as i32, true);
        input.process_key(Key::D as i32, true);

        controller.update(&mut camera, &input, 1.0);

        assert!((camera.position().length() - 3.0).abs() < EPSILON);
    }

    #[test]
    fn sprint_movement() {
        let mut camera = Camera::default();
        let mut controller = FpsCameraController::default();
        let mut input = focused_input();

        input.process_key(Key::W as i32, true);
        input.process_key(Key::LeftShift as i32, true);

        controller.update(&mut camera, &input, 1.0);

        assert!((camera.position().length() - 7.5).abs() < EPSILON);
    }

    #[test]
    fn opposing_keys() {
        let mut camera = Camera::default();
        let mut controller = FpsCameraController::default();
        let mut input = focused_input();

        input.process_key(Key::W as i32, true);
        input.process_key(Key::S as i32, true);

        controller.update(&mut camera, &input, 1.0);

        assert_eq!(camera.position(), Vector3::ZERO);
    }

    #[test]
    fn disabled_controller() {
        let mut camera = Camera::default();
        let mut controller = FpsCameraController::default();
        let mut input = focused_input();

        controller.set_enabled(false);

        input.process_key(Key::W as i32, true);

        controller.update(&mut camera, &input, 1.0);

        assert_eq!(camera.position(), Vector3::ZERO);
    }

    #[test]
    fn mouse_rotation() {
        let mut camera = Camera::default();
        let mut controller = FpsCameraController::default();
        let mut input = focused_input();

        input.process_cursor_position(Vector2::ZERO);

        input.process_cursor_position(Vector2::new(100.0, 0.0));

        controller.update(&mut camera, &input, 0.016);

        assert!(camera.forward().x > 0.0);
    }

    #[test]
    fn mouse_rotation_independent_of_delta_time() {
        let mut first = Camera::default();
        let mut second = Camera::default();

        let mut first_controller = FpsCameraController::default();

        let mut second_controller = FpsCameraController::default();

        let mut input = focused_input();

        input.process_cursor_position(Vector2::ZERO);

        input.process_cursor_position(Vector2::new(100.0, 50.0));

        first_controller.update(&mut first, &input, 0.016);

        second_controller.update(&mut second, &input, 0.033);

        assert!(first.forward().approx_eq(second.forward(), EPSILON,));
    }
}
