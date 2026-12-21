use glfw::{Context, PWindow};

use super::{capabilities::GraphicsCapabilities, render_state::RenderState, renderer::Renderer};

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

        assert!(
            self.window.is_current(),
            "Failed to activate the OpenGL context"
        );
    }

    pub fn set_texture_label(
        &mut self,
        id: crate::TextureId,
        label: impl Into<String>,
    ) -> crate::EngineResult<()> {
        self.renderer.set_texture_label(id, label.into())
    }

    pub fn texture_label(&self, id: crate::TextureId) -> Option<&str> {
        self.renderer.texture_label(id)
    }

    pub fn set_shader_label(
        &mut self,
        id: crate::ShaderId,
        label: impl Into<String>,
    ) -> crate::EngineResult<()> {
        self.renderer.set_shader_label(id, label.into())
    }

    pub fn shader_label(&self, id: crate::ShaderId) -> Option<&str> {
        self.renderer.shader_label(id)
    }

    pub fn set_mesh_label(
        &mut self,
        id: crate::MeshId,
        label: impl Into<String>,
    ) -> crate::EngineResult<()> {
        self.renderer.set_mesh_label(id, label.into())
    }

    pub fn mesh_label(&self, id: crate::MeshId) -> Option<&str> {
        self.renderer.mesh_label(id)
    }

    pub fn set_uniform_buffer_label(
        &mut self,
        id: crate::UniformBufferId,
        label: impl Into<String>,
    ) -> crate::EngineResult<()> {
        self.renderer.set_uniform_buffer_label(id, label.into())
    }

    pub fn uniform_buffer_label(&self, id: crate::UniformBufferId) -> Option<&str> {
        self.renderer.uniform_buffer_label(id)
    }

    pub fn set_shader_storage_buffer_label(
        &mut self,
        id: crate::ShaderStorageBufferId,
        label: impl Into<String>,
    ) -> crate::EngineResult<()> {
        self.renderer
            .set_shader_storage_buffer_label(id, label.into())
    }

    pub fn shader_storage_buffer_label(&self, id: crate::ShaderStorageBufferId) -> Option<&str> {
        self.renderer.shader_storage_buffer_label(id)
    }

    pub fn device(&self) -> super::GraphicsDevice<'_> {
        super::GraphicsDevice {
            renderer: self.renderer,
        }
    }

    pub fn resource_statistics(&self) -> crate::ResourceStatistics {
        self.device().resource_statistics()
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
        self.render_target_aspect_ratio().unwrap_or(1.0)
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
