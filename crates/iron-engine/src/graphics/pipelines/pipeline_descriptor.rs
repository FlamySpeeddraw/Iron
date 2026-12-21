use crate::{RenderState, ResourceId, ShaderId};

pub enum PipelineResource {}

pub type PipelineId = ResourceId<PipelineResource>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PipelineDescriptor {
    pub shader: ShaderId,
    pub render_state: RenderState,
}

impl PipelineDescriptor {
    pub const fn new(shader: ShaderId, render_state: RenderState) -> Self {
        Self {
            shader,
            render_state,
        }
    }
}
