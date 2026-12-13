use glfw::{
    Context,
    PWindow,
};

use super::{
    renderer::Renderer,
    capabilities::GraphicsCapabilities,
    render_state::RenderState,
};


#[path = "context_operations/mod.rs"]
mod context_operations;


pub struct RenderContext<'a> {
    window: &'a mut PWindow,
    renderer: &'a mut Renderer,
}


impl<'a> RenderContext<'a> {
    pub(crate) fn new(window: &'a mut PWindow, renderer: &'a mut Renderer) -> Self {
        let mut context = Self { window, renderer };

        context.ensure_current();

        context
    }


    fn ensure_current(&mut self) {
        if !self.window.is_current() {
            self.window.make_current();
        }

        assert!(self.window.is_current(), "Failed to activate the OpenGL context");
    }


    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.renderer.set_clear_color(r, g, b, a);
    }


    pub fn clear_color(&self) -> [f32; 4] {
        self.renderer.clear_color()
    }


    pub fn clear(&mut self) {
        self.ensure_current();

        self.renderer.clear();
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


    pub fn set_viewport(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.ensure_current();

        self.renderer.set_viewport(x, y, width, height);
    }


    pub fn render_state(&self) -> RenderState {
        self.renderer.render_state()
    }


    pub fn set_render_state(&mut self, state: RenderState) {
        self.ensure_current();

        self.renderer.set_render_state(state);
    }

    
    pub fn reset_render_state(&mut self) {
        self.ensure_current();

        self.renderer.reset_render_state();
    }


    pub fn capabilities(&self) -> &GraphicsCapabilities {
        self.renderer.capabilities()
    }
}
