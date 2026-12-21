use super::super::RenderContext;
use crate::{EngineResult, MeshId, PipelineCacheStatistics, PipelineDescriptor, PipelineId};

impl RenderContext<'_> {
    pub fn get_or_create_pipeline(
        &mut self,
        descriptor: PipelineDescriptor,
    ) -> EngineResult<PipelineId> {
        self.renderer.get_or_create_pipeline(descriptor)
    }

    pub fn pipeline_descriptor(&self, id: PipelineId) -> EngineResult<PipelineDescriptor> {
        self.renderer.pipeline_descriptor(id)
    }

    pub fn active_pipeline(&self) -> Option<PipelineId> {
        self.renderer.pipelines.active()
    }

    pub fn pipeline_cache_statistics(&self) -> PipelineCacheStatistics {
        self.renderer.pipelines.statistics()
    }

    pub fn bind_pipeline(&mut self, id: PipelineId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_pipeline(id)
    }

    pub fn draw_mesh_with_pipeline(
        &mut self,
        mesh: MeshId,
        pipeline: PipelineId,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_mesh_with_pipeline(mesh, pipeline)
    }

    pub fn invalidate_pipeline(&mut self, id: PipelineId) -> EngineResult<()> {
        self.renderer.invalidate_pipeline(id)
    }

    pub fn clear_pipeline_cache(&mut self) {
        self.renderer.pipelines.clear();
    }
}
