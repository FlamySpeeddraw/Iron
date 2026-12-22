use super::WindowId;
use crate::{CursorMode, InputManager, RenderContext, backend::RendererBackend};
pub(crate) trait WindowSurface: RendererBackend {
    fn input(&self) -> &InputManager;
    fn cursor_mode(&self) -> CursorMode;
    fn set_cursor_mode(&mut self, mode: CursorMode);
    fn set_clear_color(&mut self, color: [f32; 4]);
    fn size(&self) -> (i32, i32);
    fn is_open(&self) -> bool;
    fn is_renderable(&self) -> bool;
    fn close(&mut self);
    fn begin_input_frame(&mut self);
    fn process_events(&mut self);
}
pub struct Window {
    pub(super) id: WindowId,
    pub(super) surface: Box<dyn WindowSurface>,
}
impl Window {
    pub fn id(&self) -> WindowId {
        self.id
    }
    pub fn input(&self) -> &InputManager {
        self.surface.input()
    }
    pub fn cursor_mode(&self) -> CursorMode {
        self.surface.cursor_mode()
    }
    pub fn set_cursor_mode(&mut self, mode: CursorMode) {
        self.surface.set_cursor_mode(mode)
    }
    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.surface.set_clear_color([r, g, b, a])
    }
    pub fn size(&self) -> (i32, i32) {
        self.surface.size()
    }
    pub fn framebuffer_size(&self) -> (i32, i32) {
        let [w, h] = self.surface.extent();
        (w as i32, h as i32)
    }
    pub fn aspect_ratio(&self) -> f32 {
        let (w, h) = self.framebuffer_size();
        w.max(1) as f32 / h.max(1) as f32
    }
    pub fn is_open(&self) -> bool {
        self.surface.is_open()
    }
    pub fn is_renderable(&self) -> bool {
        self.surface.is_renderable()
    }
    pub fn close(&mut self) {
        self.surface.close()
    }
    pub fn render_context(&mut self) -> RenderContext<'_> {
        RenderContext::new(self.surface.as_mut())
    }
}
