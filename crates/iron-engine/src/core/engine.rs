use super::{WindowConfig, WindowId};
use crate::platform::EventLoop;
use crate::{EngineError, EngineResult, GraphicsApi, RendererBackend};

use super::{Window, WindowHandler};
struct ManagedWindow {
    window: Window,
    handler: Box<dyn WindowHandler>,
}
impl Drop for ManagedWindow {
    fn drop(&mut self) {
        self.handler.on_destroy(&mut self.window);
    }
}
struct Callback<F>(F);
impl<F: FnMut(&mut dyn RendererBackend, f32) -> EngineResult<bool>> WindowHandler for Callback<F> {
    fn on_render(&mut self, window: &mut Window, dt: f32) -> EngineResult<()> {
        if !(self.0)(window.surface.as_mut(), dt)? {
            window.close();
        }
        Ok(())
    }
}
pub struct Engine {
    windows: Vec<ManagedWindow>,
    events: EventLoop,
    next_window_id: WindowId,
    delta_time: f32,
}

impl Engine {
    pub fn new() -> EngineResult<Self> {
        Ok(Self {
            windows: Vec::new(),
            events: EventLoop::new()?,
            next_window_id: 0,
            delta_time: 0.0,
        })
    }
    fn next_id(&mut self) -> EngineResult<WindowId> {
        let id = self.next_window_id;
        self.next_window_id = id
            .checked_add(1)
            .ok_or_else(|| EngineError::new("Window ID overflow"))?;
        Ok(id)
    }
    pub fn create_backend_window<F>(
        &mut self,
        api: GraphicsApi,
        config: WindowConfig,
        handler: F,
    ) -> EngineResult<WindowId>
    where
        F: FnMut(&mut dyn RendererBackend, f32) -> EngineResult<bool> + 'static,
    {
        self.open_window(api, config, Callback(handler))
    }
    pub fn create_window<H: WindowHandler + 'static>(
        &mut self,
        config: WindowConfig,
        handler: H,
    ) -> EngineResult<WindowId> {
        self.open_window(GraphicsApi::default(), config, handler)
    }
    fn open_window<H: WindowHandler + 'static>(
        &mut self,
        api: GraphicsApi,
        config: WindowConfig,
        handler: H,
    ) -> EngineResult<WindowId> {
        let surface = api.create_surface(&self.events, config)?;
        let id = self.next_id()?;
        let mut managed = ManagedWindow {
            window: Window { id, surface },
            handler: Box::new(handler),
        };
        managed.handler.on_init(&mut managed.window)?;
        self.windows.push(managed);
        Ok(id)
    }
    pub fn close_window(&mut self, id: WindowId) -> bool {
        if let Some(window) = self
            .windows
            .iter_mut()
            .find(|window| window.window.id() == id)
        {
            window.window.close();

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
        let mut last_time = self.events.time();

        while !self.windows.is_empty() {
            let current_time = self.events.time();

            self.delta_time = (current_time - last_time) as f32;

            last_time = current_time;

            for window in &mut self.windows {
                window.window.surface.begin_input_frame();
            }

            self.events.poll();

            for window in &mut self.windows {
                window.window.surface.process_events();
            }

            self.windows.retain(|window| window.window.is_open());

            if self.windows.is_empty() {
                break;
            }

            update(self.delta_time);

            for window in &mut self.windows {
                if !window.window.is_renderable() {
                    continue;
                }

                window
                    .handler
                    .on_render(&mut window.window, self.delta_time)?;
            }

            self.windows.retain(|window| window.window.is_open());

            if !self.windows.is_empty()
                && self
                    .windows
                    .iter()
                    .all(|window| !window.window.is_renderable())
            {
                self.events.wait(std::time::Duration::from_millis(50));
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
