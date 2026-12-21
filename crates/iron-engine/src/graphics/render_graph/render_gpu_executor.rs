use crate::{RenderContext, RenderTarget, ShaderStorageBufferId, TextureId, UniformBufferId};

use super::{
    CompiledRenderGraph, RenderExternalResource, RenderExternalResources, RenderGpuResourcePool,
    RenderGraph, RenderGraphError, RenderGraphExecutor, RenderGraphResult, RenderPass,
    RenderResourceId,
};

pub struct RenderGpuPassResources<'a, 'b> {
    compiled: &'a CompiledRenderGraph,
    pool: &'a RenderGpuResourcePool,
    external: &'a RenderExternalResources<'b>,
    pass: &'a RenderPass,
    index: usize,
}

impl RenderGpuPassResources<'_, '_> {
    pub fn texture(&self, id: RenderResourceId) -> RenderGraphResult<TextureId> {
        if !self.pass.accesses_resource(id) {
            return Err(RenderGraphError::InvalidAllocation);
        }

        if let Some(resource) = self.external.get(id) {
            return resource
                .texture()
                .ok_or(RenderGraphError::InvalidAllocation);
        }

        self.pool
            .resource(self.compiled, id, self.index)
            .and_then(|resource| resource.texture())
            .ok_or(RenderGraphError::InvalidAllocation)
    }

    pub fn render_target(&self, id: RenderResourceId) -> RenderGraphResult<&RenderTarget> {
        if !self.pass.accesses_resource(id) {
            return Err(RenderGraphError::InvalidAllocation);
        }

        if let Some(RenderExternalResource::RenderTarget(target)) = self.external.get(id) {
            return Ok(target);
        }

        self.pool
            .resource(self.compiled, id, self.index)
            .and_then(|resource| resource.render_target())
            .ok_or(RenderGraphError::InvalidAllocation)
    }

    pub fn uniform_buffer(&self, id: RenderResourceId) -> RenderGraphResult<UniformBufferId> {
        if !self.pass.accesses_resource(id) {
            return Err(RenderGraphError::InvalidAllocation);
        }

        if let Some(RenderExternalResource::UniformBuffer(buffer)) = self.external.get(id) {
            return Ok(buffer);
        }

        self.pool
            .resource(self.compiled, id, self.index)
            .and_then(|resource| resource.uniform_buffer())
            .ok_or(RenderGraphError::InvalidAllocation)
    }

    pub fn shader_storage_buffer(
        &self,
        id: RenderResourceId,
    ) -> RenderGraphResult<ShaderStorageBufferId> {
        if !self.pass.accesses_resource(id) {
            return Err(RenderGraphError::InvalidAllocation);
        }

        if let Some(RenderExternalResource::ShaderStorageBuffer(buffer)) = self.external.get(id) {
            return Ok(buffer);
        }

        self.pool
            .resource(self.compiled, id, self.index)
            .and_then(|resource| resource.shader_storage_buffer())
            .ok_or(RenderGraphError::InvalidAllocation)
    }
}

#[derive(Debug, Default)]
pub struct RenderGpuExecutor {
    pool: RenderGpuResourcePool,
    executor: RenderGraphExecutor,
}

impl RenderGpuExecutor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pool(&self) -> &RenderGpuResourcePool {
        &self.pool
    }

    pub fn executor(&self) -> &RenderGraphExecutor {
        &self.executor
    }

    fn validate_external_resources(
        ctx: &RenderContext<'_>,
        graph: &RenderGraph,
        compiled: &CompiledRenderGraph,
        external: &RenderExternalResources<'_>,
        width: u32,
        height: u32,
    ) -> RenderGraphResult<()> {
        for interval in compiled.intervals() {
            let id = interval.resource();

            let logical = graph
                .resource(id)
                .ok_or(RenderGraphError::ResourceNotFound(id))?;

            if !logical.is_external() {
                if external.get(id).is_some() {
                    return Err(RenderGraphError::InvalidAllocation);
                }

                continue;
            }

            let resource = external
                .get(id)
                .ok_or(RenderGraphError::InvalidAllocation)?;

            if resource.kind() != logical.kind() {
                return Err(RenderGraphError::InvalidAllocation);
            }

            let descriptor = logical.descriptor();

            if descriptor.kind().is_image() {
                let texture = resource
                    .texture()
                    .ok_or(RenderGraphError::InvalidAllocation)?;

                let expected_size = descriptor
                    .resolve_size(width, height)
                    .ok_or(RenderGraphError::InvalidAllocation)?;

                if ctx.texture_size(texture)? != expected_size {
                    return Err(RenderGraphError::InvalidAllocation);
                }

                if Some(ctx.texture_format(texture)?) != descriptor.texture_format() {
                    return Err(RenderGraphError::InvalidAllocation);
                }

                if let RenderExternalResource::RenderTarget(target) = resource
                    && (!target.is_valid()
                        || target.has_depth() != descriptor.has_depth_attachment())
                {
                    return Err(RenderGraphError::InvalidAllocation);
                }
            }
        }

        Ok(())
    }

    pub fn execute<F>(
        &mut self,
        ctx: &mut RenderContext<'_>,
        graph: &RenderGraph,
        compiled: &CompiledRenderGraph,
        external: &RenderExternalResources<'_>,
        mut execute_pass: F,
    ) -> RenderGraphResult<()>
    where
        F: FnMut(
            &mut RenderContext<'_>,
            &RenderPass,
            &RenderGpuPassResources<'_, '_>,
        ) -> RenderGraphResult<()>,
    {
        self.executor.reset();

        if !compiled.is_current(graph) {
            return Err(RenderGraphError::StaleCompilation);
        }

        let (width, height) = ctx.framebuffer_size();

        if width <= 0 || height <= 0 {
            return Ok(());
        }

        let width = width as u32;
        let height = height as u32;

        Self::validate_external_resources(ctx, graph, compiled, external, width, height)?;

        self.pool.prepare(ctx, compiled, width, height)?;

        let pool = &self.pool;

        self.executor.execute(graph, compiled, |index, pass| {
            let resources = RenderGpuPassResources {
                compiled,
                pool,
                external,
                pass,
                index,
            };

            let profiler = ctx.cpu_profiler().clone();
            let _scope = profiler.scope(pass.name());
            let timer = ctx.begin_gpu_profile("render_graph_pass");
            let result = execute_pass(ctx, pass, &resources);

            let barrier = if pass.accesses().iter().any(|access| access.is_write()) {
                ctx.all_memory_barriers().map_err(RenderGraphError::from)
            } else {
                Ok(())
            };

            if let Some(timer) = timer {
                ctx.end_gpu_profile(timer);
            }

            result.and(barrier)
        })
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> RenderGraphResult<()> {
        self.executor.reset();

        self.pool.destroy(ctx)
    }
}
