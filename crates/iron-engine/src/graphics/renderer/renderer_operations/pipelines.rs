use super::super::Renderer;
use crate::{EngineError, EngineResult, PipelineDescriptor, PipelineId, ShaderId};

impl Renderer {
    pub(crate) fn get_or_create_pipeline(
        &mut self,
        descriptor: PipelineDescriptor,
    ) -> EngineResult<PipelineId> {
        if self.shaders.get(descriptor.shader).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }
        Ok(self.pipelines.resolve(descriptor))
    }

    pub(crate) fn pipeline_descriptor(&self, id: PipelineId) -> EngineResult<PipelineDescriptor> {
        self.pipelines
            .descriptor(id)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn bind_pipeline(&mut self, id: PipelineId) -> EngineResult<()> {
        if self.pipelines.active() == Some(id) {
            self.pipelines.skip_binding();
            return Ok(());
        }
        let descriptor = self.pipeline_descriptor(id)?;
        self.apply_pipeline(id, descriptor)
    }

    pub(in super::super) fn bind_draw_pipeline(&mut self, shader: ShaderId) -> EngineResult<()> {
        self.bind_pipeline_descriptor(PipelineDescriptor::new(shader, self.render_state))
    }

    pub(in super::super) fn bind_pipeline_descriptor(
        &mut self,
        descriptor: PipelineDescriptor,
    ) -> EngineResult<()> {
        if self.pipelines.active().is_some()
            && self.active_shader == Some(descriptor.shader)
            && self.render_state == descriptor.render_state
        {
            self.pipelines.skip_binding();
            return Ok(());
        }
        let id = self.get_or_create_pipeline(descriptor)?;
        self.apply_pipeline(id, descriptor)
    }

    fn apply_pipeline(
        &mut self,
        id: PipelineId,
        descriptor: PipelineDescriptor,
    ) -> EngineResult<()> {
        self.bind_shader(descriptor.shader)?;
        self.set_render_state(descriptor.render_state);
        self.pipelines.mark_bound(id);
        Ok(())
    }

    pub(crate) fn invalidate_pipeline(&mut self, id: PipelineId) -> EngineResult<()> {
        if self.pipelines.invalidate(id) {
            Ok(())
        } else {
            Err(EngineError::InvalidGraphicsResource)
        }
    }
}
