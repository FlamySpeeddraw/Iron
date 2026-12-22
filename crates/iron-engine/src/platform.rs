use crate::{CursorMode, InputManager, Vector2};
pub(crate) struct EventLoop(glfw::Glfw);

impl EventLoop {
    pub(crate) fn new() -> crate::EngineResult<Self> {
        glfw::init(|error, description| eprintln!("[GLFW] {error:?}: {description}"))
            .map(Self)
            .map_err(|error| crate::backend::BackendError(error.to_string()))
    }

    pub(crate) fn handle(&self) -> glfw::Glfw {
        self.0.clone()
    }

    pub(crate) fn time(&self) -> f64 {
        self.0.get_time()
    }

    pub(crate) fn poll(&mut self) {
        self.0.poll_events();
    }

    pub(crate) fn wait(&mut self, timeout: std::time::Duration) {
        self.0.wait_events_timeout(timeout.as_secs_f64());
    }
}

pub(crate) fn process(
    events: &glfw::GlfwReceiver<(f64, glfw::WindowEvent)>,
    input: &mut InputManager,
) {
    for (_, event) in glfw::flush_messages(events) {
        match event {
            glfw::WindowEvent::Key(key, _, action, _) => match action {
                glfw::Action::Press => {
                    input.process_key(key as i32, true);
                }

                glfw::Action::Release => {
                    input.process_key(key as i32, false);
                }

                glfw::Action::Repeat => {}
            },

            glfw::WindowEvent::MouseButton(button, action, _) => match action {
                glfw::Action::Press => {
                    input.process_mouse_button(button as i32, true);
                }

                glfw::Action::Release => {
                    input.process_mouse_button(button as i32, false);
                }

                glfw::Action::Repeat => {}
            },

            glfw::WindowEvent::CursorPos(x, y) => {
                input.process_cursor_position(Vector2::new(x as f32, y as f32));
            }

            glfw::WindowEvent::Scroll(x, y) => {
                input.process_scroll(Vector2::new(x as f32, y as f32));
            }

            glfw::WindowEvent::Focus(focused) => {
                input.process_focus(focused);
            }

            _ => {}
        }
    }
}

pub(crate) fn cursor(
    window: &mut glfw::PWindow,
    input: &mut InputManager,
    current: &mut CursorMode,
    mode: CursorMode,
) {
    if *current == mode {
        return;
    }

    let glfw_mode = match mode {
        CursorMode::Normal => glfw::CursorMode::Normal,
        CursorMode::Hidden => glfw::CursorMode::Hidden,
        CursorMode::Disabled => glfw::CursorMode::Disabled,
    };

    window.set_cursor_mode(glfw_mode);

    *current = mode;
    input.reset_cursor_tracking();
}
