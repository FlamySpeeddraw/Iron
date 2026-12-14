#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ButtonState {
    down: bool,
    pressed: bool,
    released: bool,
}

impl ButtonState {
    pub fn is_down(&self) -> bool {
        self.down
    }

    pub fn is_up(&self) -> bool {
        !self.down
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    pub fn is_released(&self) -> bool {
        self.released
    }

    pub(crate) fn press(&mut self) {
        if !self.down {
            self.down = true;
            self.pressed = true;
        }
    }

    pub(crate) fn release(&mut self) {
        if self.down {
            self.down = false;
            self.released = true;
        }
    }

    pub(crate) fn begin_frame(&mut self) {
        self.pressed = false;
        self.released = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state() {
        let state = ButtonState::default();

        assert!(state.is_up());
        assert!(!state.is_pressed());
        assert!(!state.is_released());
    }

    #[test]
    fn press() {
        let mut state = ButtonState::default();

        state.press();

        assert!(state.is_down());
        assert!(state.is_pressed());
    }

    #[test]
    fn hold() {
        let mut state = ButtonState::default();

        state.press();
        state.begin_frame();

        assert!(state.is_down());
        assert!(!state.is_pressed());
        assert!(!state.is_released());
    }

    #[test]
    fn release() {
        let mut state = ButtonState::default();

        state.press();
        state.begin_frame();
        state.release();

        assert!(state.is_up());
        assert!(state.is_released());
        assert!(!state.is_pressed());
    }

    #[test]
    fn repeated_press() {
        let mut state = ButtonState::default();

        state.press();
        state.begin_frame();
        state.press();

        assert!(state.is_down());
        assert!(!state.is_pressed());
    }

    #[test]
    fn press_and_release_same_frame() {
        let mut state = ButtonState::default();

        state.press();
        state.release();

        assert!(state.is_pressed());
        assert!(state.is_released());
        assert!(state.is_up());
    }

    #[test]
    fn release_and_press_same_frame() {
        let mut state = ButtonState::default();

        state.press();
        state.begin_frame();
        state.release();
        state.press();

        assert!(state.is_pressed());
        assert!(state.is_released());
        assert!(state.is_down());
    }

    #[test]
    fn release_without_press() {
        let mut state = ButtonState::default();

        state.release();

        assert!(!state.is_released());
    }
}
