use crate::{MaterialId, Matrix4, MeshId, RenderState, ShaderId};

use super::RenderPhase;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderCommand {
    pub mesh: MeshId,
    pub material: MaterialId,
    pub shader: ShaderId,
    pub model_matrix: Matrix4,
    pub render_state: RenderState,
    pub phase: RenderPhase,
    pub depth: f32,
}

impl RenderCommand {
    pub fn new(
        mesh: MeshId,
        material: MaterialId,
        shader: ShaderId,
        model_matrix: Matrix4,
        render_state: RenderState,
        depth: f32,
    ) -> Self {
        Self {
            mesh,
            material,
            shader,
            model_matrix,
            render_state,
            phase: RenderPhase::from_blend_mode(render_state.blend_mode),
            depth,
        }
    }

    pub const fn with_phase(mut self, phase: RenderPhase) -> Self {
        self.phase = phase;

        self
    }

    pub fn is_valid(&self) -> bool {
        self.model_matrix.is_finite() && self.depth.is_finite()
    }

    pub fn is_batch_compatible(&self, other: &Self) -> bool {
        self.phase.supports_batching()
            && self.phase == other.phase
            && self.mesh == other.mesh
            && self.material == other.material
            && self.shader == other.shader
            && self.render_state == other.render_state
    }
}
