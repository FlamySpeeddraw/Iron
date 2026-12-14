use iron_math::Vector2;

use super::{ButtonState, Key, MouseButton};

#[derive(Debug)]
pub struct InputManager {
    keys: [ButtonState; Key::COUNT],
    mouse_buttons: [ButtonState; MouseButton::COUNT],
    mouse_position: Vector2,
    mouse_delta: Vector2,
    scroll_delta: Vector2,
    cursor_initialized: bool,
    focused: bool,
}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            keys: [ButtonState::default(); Key::COUNT],
            mouse_buttons: [ButtonState::default(); MouseButton::COUNT],
            mouse_position: Vector2::ZERO,
            mouse_delta: Vector2::ZERO,
            scroll_delta: Vector2::ZERO,
            cursor_initialized: false,
            focused: false,
        }
    }

    pub fn key_state(&self, key: Key) -> ButtonState {
        self.keys[key.index()]
    }

    pub fn is_key_down(&self, key: Key) -> bool {
        self.key_state(key).is_down()
    }

    pub fn is_key_up(&self, key: Key) -> bool {
        self.key_state(key).is_up()
    }

    pub fn is_key_pressed(&self, key: Key) -> bool {
        self.key_state(key).is_pressed()
    }

    pub fn is_key_released(&self, key: Key) -> bool {
        self.key_state(key).is_released()
    }

    pub fn mouse_button_state(&self, button: MouseButton) -> ButtonState {
        self.mouse_buttons[button.index()]
    }

    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.mouse_button_state(button).is_down()
    }

    pub fn is_mouse_button_up(&self, button: MouseButton) -> bool {
        self.mouse_button_state(button).is_up()
    }

    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_button_state(button).is_pressed()
    }

    pub fn is_mouse_button_released(&self, button: MouseButton) -> bool {
        self.mouse_button_state(button).is_released()
    }

    pub fn mouse_position(&self) -> Vector2 {
        self.mouse_position
    }

    pub fn mouse_delta(&self) -> Vector2 {
        self.mouse_delta
    }

    pub fn scroll_delta(&self) -> Vector2 {
        self.scroll_delta
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub(crate) fn begin_frame(&mut self) {
        for state in &mut self.keys {
            state.begin_frame();
        }

        for state in &mut self.mouse_buttons {
            state.begin_frame();
        }

        self.mouse_delta = Vector2::ZERO;
        self.scroll_delta = Vector2::ZERO;
    }

    pub(crate) fn process_key(&mut self, code: i32, down: bool) {
        let Ok(index) = usize::try_from(code) else {
            return;
        };

        let Some(state) = self.keys.get_mut(index) else {
            return;
        };

        if down {
            if self.focused {
                state.press();
            }
        } else {
            state.release();
        }
    }

    pub(crate) fn process_mouse_button(&mut self, code: i32, down: bool) {
        let Ok(index) = usize::try_from(code) else {
            return;
        };

        let Some(state) = self.mouse_buttons.get_mut(index) else {
            return;
        };

        if down {
            if self.focused {
                state.press();
            }
        } else {
            state.release();
        }
    }

    pub(crate) fn process_cursor_position(&mut self, position: Vector2) {
        if !position.is_finite() {
            return;
        }

        if self.focused && self.cursor_initialized {
            self.mouse_delta += position - self.mouse_position;
        }

        self.mouse_position = position;
        self.cursor_initialized = true;
    }

    pub(crate) fn process_scroll(&mut self, delta: Vector2) {
        if self.focused && delta.is_finite() {
            self.scroll_delta += delta;
        }
    }

    pub(crate) fn process_focus(&mut self, focused: bool) {
        self.focused = focused;

        self.reset_cursor_tracking();
        self.scroll_delta = Vector2::ZERO;

        if !focused {
            self.release_all();
        }
    }

    pub(crate) fn reset_cursor_tracking(&mut self) {
        self.cursor_initialized = false;
        self.mouse_delta = Vector2::ZERO;
    }

    fn release_all(&mut self) {
        for state in &mut self.keys {
            state.release();
        }

        for state in &mut self.mouse_buttons {
            state.release();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn focused_input() -> InputManager {
        let mut input = InputManager::new();
        input.process_focus(true);
        input
    }

    #[test]
    fn default_state() {
        let input = InputManager::new();

        assert!(input.is_key_up(Key::A));
        assert!(input.is_mouse_button_up(MouseButton::Left));
        assert_eq!(input.mouse_position(), Vector2::ZERO);
        assert_eq!(input.mouse_delta(), Vector2::ZERO);
        assert_eq!(input.scroll_delta(), Vector2::ZERO);
    }

    #[test]
    fn key_press() {
        let mut input = focused_input();

        input.process_key(Key::A as i32, true);

        assert!(input.is_key_pressed(Key::A));
        assert!(input.is_key_down(Key::A));
    }

    #[test]
    fn key_hold() {
        let mut input = focused_input();

        input.process_key(Key::A as i32, true);
        input.begin_frame();

        assert!(input.is_key_down(Key::A));
        assert!(!input.is_key_pressed(Key::A));
    }

    #[test]
    fn key_release() {
        let mut input = focused_input();

        input.process_key(Key::A as i32, true);
        input.begin_frame();
        input.process_key(Key::A as i32, false);

        assert!(input.is_key_up(Key::A));
        assert!(input.is_key_released(Key::A));
    }

    #[test]
    fn multiple_keys() {
        let mut input = focused_input();

        input.process_key(Key::W as i32, true);
        input.process_key(Key::LeftShift as i32, true);

        assert!(input.is_key_down(Key::W));
        assert!(input.is_key_down(Key::LeftShift));
        assert!(!input.is_key_down(Key::A));
    }

    #[test]
    fn invalid_key_codes() {
        let mut input = focused_input();

        input.process_key(-1, true);
        input.process_key(9999, true);

        assert!(input.is_key_up(Key::A));
    }

    #[test]
    fn mouse_button_press() {
        let mut input = focused_input();

        input.process_mouse_button(MouseButton::Left as i32, true);

        assert!(input.is_mouse_button_pressed(MouseButton::Left));

        assert!(input.is_mouse_button_down(MouseButton::Left));
    }

    #[test]
    fn mouse_button_release() {
        let mut input = focused_input();

        input.process_mouse_button(MouseButton::Right as i32, true);

        input.begin_frame();

        input.process_mouse_button(MouseButton::Right as i32, false);

        assert!(input.is_mouse_button_released(MouseButton::Right));
    }

    #[test]
    fn invalid_mouse_button_codes() {
        let mut input = focused_input();

        input.process_mouse_button(-1, true);
        input.process_mouse_button(100, true);

        assert!(input.is_mouse_button_up(MouseButton::Left));
    }

    #[test]
    fn first_cursor_position() {
        let mut input = focused_input();

        input.process_cursor_position(Vector2::new(100.0, 200.0));

        assert_eq!(input.mouse_position(), Vector2::new(100.0, 200.0));

        assert_eq!(input.mouse_delta(), Vector2::ZERO);
    }

    #[test]
    fn mouse_movement() {
        let mut input = focused_input();

        input.process_cursor_position(Vector2::new(100.0, 100.0));

        input.process_cursor_position(Vector2::new(110.0, 120.0));

        assert_eq!(input.mouse_delta(), Vector2::new(10.0, 20.0));
    }

    #[test]
    fn accumulated_mouse_movement() {
        let mut input = focused_input();

        input.process_cursor_position(Vector2::ZERO);

        input.process_cursor_position(Vector2::new(10.0, 20.0));

        input.process_cursor_position(Vector2::new(15.0, 30.0));

        assert_eq!(input.mouse_delta(), Vector2::new(15.0, 30.0));
    }

    #[test]
    fn accumulated_scroll() {
        let mut input = focused_input();

        input.process_scroll(Vector2::new(0.0, 1.0));
        input.process_scroll(Vector2::new(1.0, 2.0));

        assert_eq!(input.scroll_delta(), Vector2::new(1.0, 3.0));
    }

    #[test]
    fn frame_reset() {
        let mut input = focused_input();

        input.process_key(Key::A as i32, true);
        input.process_cursor_position(Vector2::ZERO);

        input.process_cursor_position(Vector2::new(10.0, 20.0));

        input.process_scroll(Vector2::Y);
        input.begin_frame();

        assert!(input.is_key_down(Key::A));
        assert!(!input.is_key_pressed(Key::A));
        assert_eq!(input.mouse_delta(), Vector2::ZERO);
        assert_eq!(input.scroll_delta(), Vector2::ZERO);
    }

    #[test]
    fn focus_loss() {
        let mut input = focused_input();

        input.process_key(Key::W as i32, true);

        input.process_mouse_button(MouseButton::Left as i32, true);

        input.begin_frame();
        input.process_focus(false);

        assert!(!input.is_focused());
        assert!(input.is_key_up(Key::W));
        assert!(input.is_key_released(Key::W));

        assert!(input.is_mouse_button_released(MouseButton::Left));
    }

    #[test]
    fn unfocused_press() {
        let mut input = InputManager::new();

        input.process_key(Key::A as i32, true);

        assert!(input.is_key_up(Key::A));
    }

    #[test]
    fn cursor_tracking_reset() {
        let mut input = focused_input();

        input.process_cursor_position(Vector2::ZERO);
        input.reset_cursor_tracking();

        input.process_cursor_position(Vector2::new(500.0, 500.0));

        assert_eq!(input.mouse_delta(), Vector2::ZERO);
    }

    #[test]
    fn independent_input_managers() {
        let mut first = focused_input();
        let second = focused_input();

        first.process_key(Key::A as i32, true);

        assert!(first.is_key_down(Key::A));
        assert!(second.is_key_up(Key::A));
    }
}
