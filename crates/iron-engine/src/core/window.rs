use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};

use crate::{
    error::{EngineError, EngineResult},
    graphics::{RenderContext, Renderer},
};

use super::WindowHandler;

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
        }
    }
}

pub struct Window {
    id: WindowId,
    handler: Option<Box<dyn WindowHandler>>,
    renderer: Renderer,
    events: GlfwReceiver<(f64, WindowEvent)>,
    shutdown_complete: bool,
    window: PWindow,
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
        let (window, events, gl) = Self::init_window(glfw, &config)?;
        let renderer = Renderer::new(gl, config.clear_color, config.debug_context);
        let mut window = Self {
            id,
            handler: Some(Box::new(handler)),
            renderer,
            events,
            shutdown_complete: false,
            window,
        };

        if let Err(error) = window.initialize() {
            window.shutdown();

            return Err(error);
        }

        Ok(window)
    }

    fn init_window(
        glfw: &mut Glfw,
        config: &WindowConfig,
    ) -> EngineResult<(PWindow, GlfwReceiver<(f64, WindowEvent)>, glow::Context)> {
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
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    self.window.set_should_close(true);
                }

                _ => {}
            }
        }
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

        self.renderer.begin_frame(width, height);

        let result = if let Some(mut handler) = self.handler.take() {
            let result = handler.on_render(self, delta_time);

            self.handler = Some(handler);

            result
        } else {
            Ok(())
        };

        self.make_current();

        self.renderer.end_frame();

        result
    }

    pub(crate) fn swap_buffers(&mut self) {
        self.make_current();

        self.window.swap_buffers();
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
