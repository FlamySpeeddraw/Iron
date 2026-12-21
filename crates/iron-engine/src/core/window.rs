use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};

use crate::{
    error::{EngineError, EngineResult},
    graphics::{RenderContext, Renderer},
};

use super::WindowHandler;

use crate::input::{CursorMode, InputManager};
use iron_math::Vector2;

type WindowEventReceiver = GlfwReceiver<(f64, WindowEvent)>;

type WindowInitialization = (PWindow, WindowEventReceiver, glow::Context);

pub type WindowId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VSync {
    Disabled,
    Enabled,
}

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub vsync: VSync,
    pub clear_color: [f32; 4],
    pub debug_context: bool,
    pub asynchronous_uploads: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            title: String::from("Iron Engine"),
            vsync: VSync::Enabled,
            clear_color: [1.0, 1.0, 1.0, 1.0],
            debug_context: cfg!(debug_assertions),
            asynchronous_uploads: false,
        }
    }
}

pub struct Window {
    id: WindowId,
    handler: Option<Box<dyn WindowHandler>>,
    renderer: Renderer,
    events: WindowEventReceiver,
    shutdown_complete: bool,
    window: PWindow,
    input: InputManager,
    cursor_mode: CursorMode,
}

impl Window {
    pub(crate) fn new<H>(
        glfw: &mut Glfw,
        id: WindowId,
        config: WindowConfig,
        handler: H,
    ) -> EngineResult<Self>
    where
        H: WindowHandler + 'static,
    {
        let (mut window, events, gl) = Self::init_window(glfw, &config)?;

        let mut renderer = Renderer::new(gl, config.clear_color, config.debug_context, |name| {
            window
                .get_proc_address(name)
                .map_or(std::ptr::null(), |p| p as *const std::ffi::c_void)
        });

        if config.asynchronous_uploads {
            let result = Self::create_shared_window(glfw, &mut window).and_then(|shared_window| {
                crate::graphics::shared_context::SharedGpuContext::new(shared_window).map_err(
                    |error| {
                        eprintln!("[Shared OpenGL Context] {error}");

                        EngineError::OpenGlContextCreation
                    },
                )
            });

            window.make_current();

            match result {
                Ok(context) => {
                    renderer.set_shared_gpu_context(context);
                }

                Err(error) => {
                    renderer.shutdown();

                    return Err(error);
                }
            }
        }

        let mut input = InputManager::new();

        input.process_focus(window.is_focused());

        let (x, y) = window.get_cursor_pos();

        input.process_cursor_position(Vector2::new(x as f32, y as f32));

        let mut window = Self {
            id,
            handler: Some(Box::new(handler)),
            renderer,
            events,
            shutdown_complete: false,
            window,
            input,
            cursor_mode: CursorMode::Normal,
        };

        if let Err(error) = window.initialize() {
            window.shutdown();

            return Err(error);
        }

        Ok(window)
    }

    fn init_window(glfw: &mut Glfw, config: &WindowConfig) -> EngineResult<WindowInitialization> {
        glfw.window_hint(glfw::WindowHint::OpenGlDebugContext(config.debug_context));

        let (mut window, events) = glfw
            .create_window(
                config.width,
                config.height,
                &config.title,
                glfw::WindowMode::Windowed,
            )
            .ok_or_else(|| EngineError::WindowCreation {
                title: config.title.clone(),
                width: config.width,
                height: config.height,
            })?;

        window.make_current();

        if !window.is_current() {
            return Err(EngineError::OpenGlContextCreation);
        }

        window.set_key_polling(true);
        window.set_framebuffer_size_polling(true);
        window.set_mouse_button_polling(true);
        window.set_cursor_pos_polling(true);
        window.set_scroll_polling(true);
        window.set_focus_polling(true);

        if window.get_proc_address("glGetString").is_none() {
            return Err(EngineError::OpenGlContextCreation);
        }

        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                window
                    .get_proc_address(name)
                    .map_or(std::ptr::null(), |ptr| ptr as *const std::ffi::c_void)
            })
        };

        glfw.set_swap_interval(match config.vsync {
            VSync::Disabled => glfw::SwapInterval::None,
            VSync::Enabled => glfw::SwapInterval::Sync(1),
        });

        Ok((window, events, gl))
    }

    fn create_shared_window(glfw: &mut Glfw, parent: &mut PWindow) -> EngineResult<PWindow> {
        glfw.window_hint(glfw::WindowHint::Visible(false));

        let result =
            parent.create_shared(1, 1, "Iron Engine GPU Worker", glfw::WindowMode::Windowed);

        glfw.window_hint(glfw::WindowHint::Visible(true));

        let (window, _) = result.ok_or(EngineError::OpenGlContextCreation)?;

        parent.make_current();

        Ok(window)
    }

    fn initialize(&mut self) -> EngineResult<()> {
        self.make_current();

        if let Some(mut handler) = self.handler.take() {
            let result = handler.on_init(self);

            self.handler = Some(handler);

            result
        } else {
            Ok(())
        }
    }

    pub(crate) fn process_events(&mut self) {
        for (_, event) in glfw::flush_messages(&self.events) {
            match event {
                glfw::WindowEvent::Key(key, _, action, _) => match action {
                    glfw::Action::Press => {
                        self.input.process_key(key as i32, true);
                    }

                    glfw::Action::Release => {
                        self.input.process_key(key as i32, false);
                    }

                    glfw::Action::Repeat => {}
                },

                glfw::WindowEvent::MouseButton(button, action, _) => match action {
                    glfw::Action::Press => {
                        self.input.process_mouse_button(button as i32, true);
                    }

                    glfw::Action::Release => {
                        self.input.process_mouse_button(button as i32, false);
                    }

                    glfw::Action::Repeat => {}
                },

                glfw::WindowEvent::CursorPos(x, y) => {
                    self.input
                        .process_cursor_position(Vector2::new(x as f32, y as f32));
                }

                glfw::WindowEvent::Scroll(x, y) => {
                    self.input.process_scroll(Vector2::new(x as f32, y as f32));
                }

                glfw::WindowEvent::Focus(focused) => {
                    self.input.process_focus(focused);
                }

                _ => {}
            }
        }
    }

    pub(crate) fn begin_input_frame(&mut self) {
        self.input.begin_frame();
    }

    pub fn input(&self) -> &InputManager {
        &self.input
    }

    pub fn cursor_mode(&self) -> CursorMode {
        self.cursor_mode
    }

    pub fn set_cursor_mode(&mut self, mode: CursorMode) {
        if self.cursor_mode == mode {
            return;
        }

        let glfw_mode = match mode {
            CursorMode::Normal => glfw::CursorMode::Normal,
            CursorMode::Hidden => glfw::CursorMode::Hidden,
            CursorMode::Disabled => glfw::CursorMode::Disabled,
        };

        self.window.set_cursor_mode(glfw_mode);

        self.cursor_mode = mode;
        self.input.reset_cursor_tracking();
    }

    pub(crate) fn make_current(&mut self) {
        if !self.window.is_current() {
            self.window.make_current();
        }

        assert!(
            self.window.is_current(),
            "Failed to activate the window OpenGL context"
        );
    }

    pub(crate) fn render(&mut self, delta_time: f32) -> EngineResult<()> {
        self.make_current();

        let (width, height) = self.framebuffer_size();

        let profiler = self.renderer.cpu_profiler().clone();
        let _frame_scope = profiler.scope("render_frame");

        {
            let _scope = profiler.scope("begin_frame");
            self.renderer.begin_frame(width, height)?;
        }

        let result = if let Some(mut handler) = self.handler.take() {
            let _scope = profiler.scope("on_render");
            let result = handler.on_render(self, delta_time);

            self.handler = Some(handler);

            result
        } else {
            Ok(())
        };

        self.make_current();

        let _scope = profiler.scope("end_frame");
        self.renderer.end_frame();

        result
    }

    pub(crate) fn swap_buffers(&mut self) {
        self.make_current();

        if self.renderer.profiling_enabled() {
            let profiler = self.renderer.cpu_profiler().clone();
            let _scope = profiler.scope("presentation");

            let start = std::time::Instant::now();

            self.window.swap_buffers();

            self.renderer.record_presentation(start.elapsed());
        } else {
            self.window.swap_buffers();
        }
    }

    pub(crate) fn shutdown(&mut self) {
        if self.shutdown_complete {
            return;
        }

        self.shutdown_complete = true;

        self.make_current();

        if let Some(mut handler) = self.handler.take() {
            handler.on_destroy(self);

            drop(handler);
        }

        self.make_current();

        self.renderer.shutdown();
    }

    pub fn render_context(&mut self) -> RenderContext<'_> {
        RenderContext::new(&mut self.window, &mut self.renderer)
    }

    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.renderer.set_clear_color(r, g, b, a);
    }

    pub fn id(&self) -> WindowId {
        self.id
    }

    pub fn size(&self) -> (i32, i32) {
        self.window.get_size()
    }

    pub fn framebuffer_size(&self) -> (i32, i32) {
        self.window.get_framebuffer_size()
    }

    pub fn aspect_ratio(&self) -> f32 {
        let (width, height) = self.framebuffer_size();

        if width <= 0 || height <= 0 {
            return 1.0;
        }

        width as f32 / height as f32
    }

    pub fn is_open(&self) -> bool {
        !self.window.should_close()
    }

    pub fn is_renderable(&self) -> bool {
        let (width, height) = self.framebuffer_size();

        self.is_open() && !self.window.is_iconified() && width > 0 && height > 0
    }

    pub fn close(&mut self) {
        self.window.set_should_close(true);
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.shutdown();
    }
}
