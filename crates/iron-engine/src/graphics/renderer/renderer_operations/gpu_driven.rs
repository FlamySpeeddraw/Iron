use super::super::Renderer;
use crate::{EngineError, EngineResult, GpuAllocationId, MeshId, ShaderId, ShaderStorageBufferId};
impl Renderer {
    pub(crate) fn gpu_draw_index_count(&self, mesh: MeshId) -> EngineResult<u32> {
        self.meshes
            .get(mesh)
            .map(|m| m.index_count() as u32)
            .ok_or(EngineError::InvalidGraphicsResource)
    }
    pub(crate) fn bind_visible_instances(&self, shader: ShaderId) -> EngineResult<()> {
        self.check_gl_error()?;
        self.shaders
            .get(shader)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .bind_visible_instances(&self.gl)?;
        self.check_gl_error()
    }
    pub(crate) fn owns_storage(&self, id: ShaderStorageBufferId) -> bool {
        self.shader_storage_buffers.get(id).is_some()
    }
    pub(crate) fn storage_binding(
        &self,
        binding: u32,
    ) -> Option<(ShaderStorageBufferId, Option<GpuAllocationId>)> {
        self.shader_storage_buffer_bindings.get(&binding).copied()
    }
}
