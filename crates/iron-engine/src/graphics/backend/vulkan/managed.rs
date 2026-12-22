use super::{BackendResult, VulkanBackend};
use crate::{CursorMode, InputManager, VSync, WindowConfig, core::WindowSurface};
impl VulkanBackend {
    pub(crate) fn managed(
        events: &crate::platform::EventLoop,
        config: WindowConfig,
    ) -> BackendResult<Self> {
        let mut backend = Self::from_glfw(
            events.handle(),
            config.width,
            config.height,
            &config.title,
            config.vsync == VSync::Enabled,
            config.debug_context,
        )?;
        backend.asynchronous_uploads = config.asynchronous_uploads;
        backend.clear_color = config.clear_color;
        Ok(backend)
    }
}
impl WindowSurface for VulkanBackend {
    fn input(&self) -> &InputManager {
        &self.input
    }
    fn cursor_mode(&self) -> CursorMode {
        self.cursor
    }
    fn set_cursor_mode(&mut self, mode: CursorMode) {
        VulkanBackend::set_cursor_mode(self, mode)
    }
    fn set_clear_color(&mut self, color: [f32; 4]) {
        self.clear_color = color
    }
    fn size(&self) -> (i32, i32) {
        self.window.get_size()
    }
    fn close(&mut self) {
        self.window.set_should_close(true)
    }
    fn is_open(&self) -> bool {
        !self.window.should_close()
    }
    fn is_renderable(&self) -> bool {
        let (w, h) = self.window.get_framebuffer_size();
        w > 0 && h > 0 && !self.window.is_iconified()
    }
    fn begin_input_frame(&mut self) {
        self.input.begin_frame()
    }
    fn process_events(&mut self) {
        crate::platform::process(&self.events, &mut self.input)
    }
}
