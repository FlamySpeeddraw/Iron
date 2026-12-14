use glfw::Glfw;

use crate::{error::EngineResult, graphics::OpenGlVersion};

use super::{Window, WindowConfig, WindowHandler, WindowId};

pub struct Engine {
    windows: Vec<Window>,
    glfw: Glfw,
    next_window_id: WindowId,
    delta_time: f32,
}

impl Engine {
    pub fn new() -> EngineResult<Self> {
        Self::with_opengl_version(OpenGlVersion::DEFAULT)
    }

    pub fn with_opengl_version(version: OpenGlVersion) -> EngineResult<Self> {
        let mut glfw = glfw::init(|error, description| {
            eprintln!("[GLFW] {:?}: {}", error, description);
        })?;

        glfw.window_hint(glfw::WindowHint::ContextVersion(
            version.major,
            version.minor,
        ));
        glfw.window_hint(glfw::WindowHint::OpenGlProfile(
            glfw::OpenGlProfileHint::Core,
        ));

        #[cfg(target_os = "macos")]
        glfw.window_hint(glfw::WindowHint::OpenGlForwardCompat(true));

        Ok(Self {
            windows: Vec::new(),
            glfw,
            next_window_id: 0,
            delta_time: 0.0,
        })
    }

    pub fn create_window<H>(&mut self, config: WindowConfig, handler: H) -> EngineResult<WindowId>
    where
        H: WindowHandler + 'static,
    {
        let id = self.next_window_id;

        self.next_window_id = self
            .next_window_id
            .checked_add(1)
            .expect("Window ID overflow");

        let window = Window::new(&mut self.glfw, id, config, handler)?;

        self.windows.push(window);

        Ok(id)
    }

    pub fn close_window(&mut self, id: WindowId) -> bool {
        if let Some(window) = self.windows.iter_mut().find(|window| window.id() == id) {
            window.close();

            true
        } else {
            false
        }
    }

    pub fn window_count(&self) -> usize {
        self.windows.len()
    }

    pub fn delta_time(&self) -> f32 {
        self.delta_time
    }

    pub fn run<F>(&mut self, mut update: F) -> EngineResult<()>
    where
        F: FnMut(f32),
    {
        let result = self.run_loop(&mut update);

        if result.is_err() {
            self.windows.clear();
        }

        result
    }

    fn run_loop<F>(&mut self, update: &mut F) -> EngineResult<()>
    where
        F: FnMut(f32),
    {
        let mut last_time = self.glfw.get_time();

        while !self.windows.is_empty() {
            let current_time = self.glfw.get_time();

            self.delta_time = (current_time - last_time) as f32;

            last_time = current_time;

            for window in &mut self.windows {
                window.begin_input_frame();
            }

            self.glfw.poll_events();

            for window in &mut self.windows {
                window.process_events();
            }

            self.windows.retain(|window| window.is_open());

            if self.windows.is_empty() {
                break;
            }

            update(self.delta_time);

            for window in &mut self.windows {
                if !window.is_renderable() {
                    continue;
                }

                window.render(self.delta_time)?;

                if window.is_open() {
                    window.swap_buffers();
                }
            }

            self.windows.retain(|window| window.is_open());

            if !self.windows.is_empty() && self.windows.iter().all(|window| !window.is_renderable())
            {
                self.glfw.wait_events_timeout(0.05);
            }
        }

        Ok(())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.windows.clear();
    }
}
