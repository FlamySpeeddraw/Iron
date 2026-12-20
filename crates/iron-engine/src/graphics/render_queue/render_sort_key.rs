use std::cmp::Ordering;

use crate::{MaterialId, MeshId, RenderState, ShaderId};

use super::{RenderCommand, RenderPhase, RenderSortMode};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderSortKey {
    pub phase: RenderPhase,
    pub shader: ShaderId,
    pub material: MaterialId,
    pub mesh: MeshId,
    pub state: u32,
    pub depth: f32,
}

impl RenderSortKey {
    pub fn from_command(command: &RenderCommand) -> Self {
        Self {
            phase: command.phase,
            shader: command.shader,
            material: command.material,
            mesh: command.mesh,
            state: Self::encode_state(command.render_state),
            depth: command.depth,
        }
    }

    pub const fn encode_state(state: RenderState) -> u32 {
        (state.polygon_mode as u32)
            | ((state.cull_mode as u32) << 2)
            | ((state.front_face as u32) << 4)
            | ((state.depth_test as u32) << 5)
            | ((state.depth_write as u32) << 6)
            | ((state.depth_function as u32) << 7)
            | ((state.blend_mode as u32) << 10)
    }

    pub fn compare(&self, other: &Self, mode: RenderSortMode) -> Ordering {
        let phase_order = self.phase.cmp(&other.phase);

        if phase_order != Ordering::Equal {
            return phase_order;
        }

        if self.phase.is_transparent() {
            return other.depth.total_cmp(&self.depth);
        }

        match mode {
            RenderSortMode::SubmissionOrder => Ordering::Equal,

            RenderSortMode::FrontToBack => self.depth.total_cmp(&other.depth),

            RenderSortMode::BackToFront => other.depth.total_cmp(&self.depth),

            RenderSortMode::StateOptimized => self
                .shader
                .cmp(&other.shader)
                .then_with(|| self.state.cmp(&other.state))
                .then_with(|| self.material.cmp(&other.material))
                .then_with(|| self.mesh.cmp(&other.mesh))
                .then_with(|| self.depth.total_cmp(&other.depth)),
        }
    }
}

impl From<&RenderCommand> for RenderSortKey {
    fn from(command: &RenderCommand) -> Self {
        Self::from_command(command)
    }
}
