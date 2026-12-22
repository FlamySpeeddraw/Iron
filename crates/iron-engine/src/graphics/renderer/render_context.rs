use crate::{
    EngineResult, GraphicsDevice, Scene, SceneRenderer,
    backend::{CommandBuffer, CommandReport, RendererBackend},
};
pub struct RenderContext<'a> {
    renderer: &'a mut dyn RendererBackend,
}
impl<'a> RenderContext<'a> {
    pub fn new(renderer: &'a mut dyn RendererBackend) -> Self {
        Self { renderer }
    }
    pub fn backend(&mut self) -> &mut dyn RendererBackend {
        self.renderer
    }
    pub fn device(&self) -> GraphicsDevice<'_> {
        self.renderer.device()
    }
    pub fn render_scene(
        &mut self,
        renderer: &mut SceneRenderer,
        scene: &Scene,
    ) -> EngineResult<bool> {
        renderer.render(self.renderer, scene)
    }
    pub fn submit(&mut self, commands: &mut CommandBuffer<'_>) -> EngineResult<CommandReport> {
        commands.submit(self.renderer)
    }
}
