use crate::{
    Bloom, CompiledRenderGraph, HdrPipeline, RenderContext, RenderExternalResources,
    RenderGpuExecutor, RenderGraph, RenderGraphCompiler, RenderGraphError, RenderGraphExecutor,
    RenderGraphResult, RenderPassDescriptor, RenderPassId, RenderResourceDescriptor,
    RenderResourceId, RenderResourceSize, Scene, TextureFormat,
};

use super::SceneRenderer;

#[derive(Debug)]
pub struct SceneRenderGraph {
    graph: RenderGraph,
    compiled: CompiledRenderGraph,
    executor: RenderGraphExecutor,
    gpu_graph: RenderGraph,
    gpu_compiled: CompiledRenderGraph,
    gpu_executor: RenderGpuExecutor,
    shadow_pass: RenderPassId,
    camera_pass: RenderPassId,
    lighting_pass: RenderPassId,
    skybox_pass: RenderPassId,
    gpu_shadow_pass: RenderPassId,
    gpu_camera_pass: RenderPassId,
    gpu_lighting_pass: RenderPassId,
    gpu_skybox_pass: RenderPassId,
    gpu_present_pass: RenderPassId,
    hdr_target: RenderResourceId,
}

impl SceneRenderGraph {
    pub fn new() -> RenderGraphResult<Self> {
        let mut graph = RenderGraph::with_name("Scene Render Graph");

        let shadow_pass = graph.add_pass(RenderPassDescriptor::graphics("Shadow Pass"))?;

        let camera_pass = graph
            .add_pass(RenderPassDescriptor::graphics("Camera Pass").with_dependency(shadow_pass))?;

        let lighting_pass = graph.add_pass(
            RenderPassDescriptor::graphics("Lighting Pass").with_dependency(camera_pass),
        )?;

        let skybox_pass = graph.add_pass(
            RenderPassDescriptor::graphics("Skybox Pass").with_dependency(lighting_pass),
        )?;

        let compiled = RenderGraphCompiler::new().compile(&graph)?;

        let mut gpu_graph = RenderGraph::with_name("Scene GPU Render Graph");

        let hdr_target = gpu_graph.add_resource(
            "HDR Scene Target",
            RenderResourceDescriptor::render_target(
                RenderResourceSize::full_resolution(),
                TextureFormat::Rgba16F,
                true,
            ),
        )?;

        let gpu_shadow_pass = gpu_graph.add_pass(RenderPassDescriptor::graphics("Shadow Pass"))?;

        let gpu_camera_pass = gpu_graph.add_pass(
            RenderPassDescriptor::graphics("Camera Pass").with_dependency(gpu_shadow_pass),
        )?;

        let gpu_lighting_pass = gpu_graph.add_pass(
            RenderPassDescriptor::graphics("Lighting Pass")
                .with_dependency(gpu_camera_pass)
                .write(hdr_target),
        )?;

        let gpu_skybox_pass = gpu_graph.add_pass(
            RenderPassDescriptor::graphics("Skybox Pass")
                .with_dependency(gpu_lighting_pass)
                .read(hdr_target)
                .write(hdr_target),
        )?;

        let gpu_present_pass = gpu_graph.add_pass(
            RenderPassDescriptor::present("Presentation Pass")
                .with_dependency(gpu_skybox_pass)
                .read(hdr_target),
        )?;

        let gpu_compiled = RenderGraphCompiler::new().compile(&gpu_graph)?;

        Ok(Self {
            graph,
            compiled,
            executor: RenderGraphExecutor::new(),
            gpu_graph,
            gpu_compiled,
            gpu_executor: RenderGpuExecutor::new(),
            shadow_pass,
            camera_pass,
            lighting_pass,
            skybox_pass,
            gpu_shadow_pass,
            gpu_camera_pass,
            gpu_lighting_pass,
            gpu_skybox_pass,
            gpu_present_pass,
            hdr_target,
        })
    }

    pub fn graph(&self) -> &RenderGraph {
        &self.graph
    }

    pub fn compiled(&self) -> &CompiledRenderGraph {
        &self.compiled
    }

    pub fn executor(&self) -> &RenderGraphExecutor {
        &self.executor
    }

    pub fn gpu_graph(&self) -> &RenderGraph {
        &self.gpu_graph
    }

    pub fn gpu_compiled(&self) -> &CompiledRenderGraph {
        &self.gpu_compiled
    }

    pub fn gpu_executor(&self) -> &RenderGpuExecutor {
        &self.gpu_executor
    }

    fn render_internal(
        &mut self,
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        hdr_output: bool,
    ) -> RenderGraphResult<()> {
        self.executor.reset();

        let frame = SceneRenderer::prepare_frame(scene, ctx)?;

        let shadow_pass = self.shadow_pass;
        let camera_pass = self.camera_pass;
        let lighting_pass = self.lighting_pass;
        let skybox_pass = self.skybox_pass;

        self.executor
            .execute(&self.graph, &self.compiled, |_, pass| {
                ctx.profile_render_pass(pass.name(), |ctx| {
                    let id = pass.id();

                    if id == shadow_pass {
                        SceneRenderer::execute_shadow_pass(scene, ctx, &frame)?;
                    } else if id == camera_pass {
                        SceneRenderer::execute_camera_pass(ctx, &frame)?;
                    } else if id == lighting_pass {
                        SceneRenderer::execute_lighting_pass(scene, ctx, &frame, hdr_output)?;
                    } else if id == skybox_pass {
                        SceneRenderer::execute_skybox_pass(scene, ctx, &frame)?;
                    } else {
                        return Err(RenderGraphError::PassNotFound(id));
                    }

                    Ok(())
                })
            })
    }

    fn render_gpu_internal(
        &mut self,
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        pipeline: &mut HdrPipeline,
        mut bloom: Option<&mut Bloom>,
    ) -> RenderGraphResult<()> {
        self.executor.reset();

        let (width, height) = ctx.framebuffer_size();

        if width <= 0 || height <= 0 {
            return Ok(());
        }

        pipeline.resize(ctx, width as u32, height as u32)?;

        let shadow_pass = self.gpu_shadow_pass;
        let camera_pass = self.gpu_camera_pass;
        let lighting_pass = self.gpu_lighting_pass;
        let skybox_pass = self.gpu_skybox_pass;
        let present_pass = self.gpu_present_pass;
        let hdr_target = self.hdr_target;

        let external = RenderExternalResources::new();
        let mut frame = None;

        self.gpu_executor.execute(
            ctx,
            &self.gpu_graph,
            &self.gpu_compiled,
            &external,
            |ctx, pass, resources| {
                let id = pass.id();

                if id == shadow_pass {
                    let prepared = SceneRenderer::prepare_frame(scene, ctx)?;

                    SceneRenderer::execute_shadow_pass(scene, ctx, &prepared)?;

                    frame = Some(prepared);
                } else if id == camera_pass {
                    let frame = frame.as_ref().ok_or(RenderGraphError::InvalidAllocation)?;

                    SceneRenderer::execute_camera_pass(ctx, frame)?;
                } else if id == lighting_pass {
                    let frame = frame.as_ref().ok_or(RenderGraphError::InvalidAllocation)?;

                    let target = resources.render_target(hdr_target)?;

                    target.render(ctx, |ctx| {
                        ctx.clear();

                        SceneRenderer::execute_lighting_pass(scene, ctx, frame, true)
                    })?;
                } else if id == skybox_pass {
                    let frame = frame.as_ref().ok_or(RenderGraphError::InvalidAllocation)?;

                    let target = resources.render_target(hdr_target)?;

                    target.render(ctx, |ctx| {
                        SceneRenderer::execute_skybox_pass(scene, ctx, frame)
                    })?;
                } else if id == present_pass {
                    let mut output = resources.texture(hdr_target)?;

                    if let Some(bloom) = bloom.as_deref_mut() {
                        output = bloom.apply(ctx, output)?;
                    }

                    output = pipeline.process(ctx, output)?;

                    pipeline.present(ctx, output)?;
                } else {
                    return Err(RenderGraphError::PassNotFound(id));
                }

                Ok(())
            },
        )
    }

    pub fn render(
        &mut self,
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
    ) -> RenderGraphResult<()> {
        self.render_internal(scene, ctx, false)
    }

    pub fn render_hdr(
        &mut self,
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
    ) -> RenderGraphResult<()> {
        self.render_internal(scene, ctx, true)
    }

    pub fn render_with_hdr(
        &mut self,
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        pipeline: &mut HdrPipeline,
    ) -> RenderGraphResult<()> {
        self.render_gpu_internal(scene, ctx, pipeline, None)
    }

    pub fn render_with_bloom(
        &mut self,
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        pipeline: &mut HdrPipeline,
        bloom: &mut Bloom,
    ) -> RenderGraphResult<()> {
        self.render_gpu_internal(scene, ctx, pipeline, Some(bloom))
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> RenderGraphResult<()> {
        self.executor.reset();
        self.gpu_executor.destroy(ctx)
    }
}
