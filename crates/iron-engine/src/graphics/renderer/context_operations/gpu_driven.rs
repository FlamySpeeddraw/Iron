use super::super::RenderContext;
use crate::{EngineResult, MeshId, ShaderId};
impl RenderContext<'_> {
    pub(crate) fn gpu_draw_index_count(&self, mesh: MeshId) -> EngineResult<u32> {
        self.renderer.gpu_draw_index_count(mesh)
    }
    pub(crate) fn bind_visible_instances(&mut self, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_visible_instances(shader)
    }
    pub(crate) fn owns_storage(&self, id: crate::ShaderStorageBufferId) -> bool {
        self.renderer.owns_storage(id)
    }
    pub(crate) fn with_storage_bindings<const N: usize>(
        &mut self,
        bindings: [u32; N],
        execute: impl FnOnce(&mut Self) -> EngineResult<()>,
    ) -> EngineResult<()> {
        let old = bindings.map(|binding| self.renderer.storage_binding(binding));
        let mut result = execute(self);
        for (binding, value) in bindings.into_iter().zip(old) {
            if self.renderer.storage_binding(binding) == value {
                continue;
            }
            result = result.and(match value {
                None => self.unbind_shader_storage_buffer(binding),
                Some((_, Some(allocation))) => self.bind_gpu_allocation(allocation, binding),
                Some((buffer, None)) => self.bind_shader_storage_buffer(buffer, binding),
            });
        }
        result
    }
}
