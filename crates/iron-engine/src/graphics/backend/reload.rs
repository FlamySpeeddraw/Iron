use super::{BackendResult, RendererBackend, SampledTexture};
use crate::TextureId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderSlot {
    Compute,
    Vertex,
    Fragment,
    AdditionalCompute(usize),
    PostVertex(usize),
    PostFragment(usize),
}

pub trait ReloadBackend: RendererBackend {
    fn replace_program<T>(
        &mut self,
        build: impl FnOnce(&mut dyn RendererBackend) -> BackendResult<T>,
    ) -> BackendResult<T>
    where
        Self: Sized;
    fn replace_shader(&mut self, slot: ShaderSlot, source: &str) -> BackendResult<()>;
    fn replace_sampled_texture(
        &mut self,
        id: TextureId,
        source: &SampledTexture,
    ) -> BackendResult<()>;
}
