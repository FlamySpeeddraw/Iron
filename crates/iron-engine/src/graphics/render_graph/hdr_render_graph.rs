use std::collections::BTreeMap;

use crate::{BloomConfig, GraphBloom, GraphToneMapping, HdrConfig, RenderContext, TextureFormat};

use super::{
    CompiledRenderGraph, RenderExternalResources, RenderGpuExecutor, RenderGraph,
    RenderGraphCompiler, RenderGraphError, RenderGraphResult, RenderPassDescriptor, RenderPassId,
    RenderResourceDescriptor, RenderResourceId, RenderResourceSize,
};

#[derive(Debug, Clone, Copy)]
enum HdrGraphOperation {
    Scene {
        output: RenderResourceId,
    },
    Extract {
        input: RenderResourceId,
        output: RenderResourceId,
    },
    Blur {
        input: RenderResourceId,
        output: RenderResourceId,
        horizontal: bool,
    },
    Composite {
        scene: RenderResourceId,
        bloom: RenderResourceId,
        output: RenderResourceId,
    },
    Present {
        input: RenderResourceId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HdrGraphLayout {
    bloom_enabled: bool,
    iterations: u32,
    downsample_factor: u32,
}

impl HdrGraphLayout {
    fn from_config(config: BloomConfig) -> Self {
        let enabled = config.enabled && config.intensity > 0.0;

        Self {
            bloom_enabled: enabled,
            iterations: if enabled { config.iterations } else { 0 },
            downsample_factor: if enabled { config.downsample_factor } else { 1 },
        }
    }
}

#[derive(Debug)]
pub struct HdrRenderGraph {
    graph: RenderGraph,
    compiled: CompiledRenderGraph,
    executor: RenderGpuExecutor,
    operations: BTreeMap<RenderPassId, HdrGraphOperation>,
    layout: HdrGraphLayout,
    bloom: GraphBloom,
    tone_mapping: GraphToneMapping,
}

impl HdrRenderGraph {
    pub fn new(
        ctx: &mut RenderContext<'_>,
        hdr_config: HdrConfig,
        bloom_config: BloomConfig,
    ) -> RenderGraphResult<Self> {
        if !hdr_config.is_valid() || !bloom_config.is_valid() {
            return Err(RenderGraphError::InvalidAllocation);
        }

        let layout = HdrGraphLayout::from_config(bloom_config);

        let (graph, compiled, operations) = Self::build(layout)?;

        let mut bloom = GraphBloom::new(ctx, bloom_config)?;

        let tone_mapping = match GraphToneMapping::new(ctx, hdr_config) {
            Ok(tone_mapping) => tone_mapping,
            Err(error) => {
                let _ = bloom.destroy(ctx);
                return Err(error.into());
            }
        };

        Ok(Self {
            graph,
            compiled,
            executor: RenderGpuExecutor::new(),
            operations,
            layout,
            bloom,
            tone_mapping,
        })
    }

    fn build(
        layout: HdrGraphLayout,
    ) -> RenderGraphResult<(
        RenderGraph,
        CompiledRenderGraph,
        BTreeMap<RenderPassId, HdrGraphOperation>,
    )> {
        let mut graph = RenderGraph::with_name("HDR Render Graph");

        let mut operations = BTreeMap::new();

        let hdr = graph.add_resource(
            "HDR Scene",
            RenderResourceDescriptor::render_target(
                RenderResourceSize::full_resolution(),
                TextureFormat::Rgba16F,
                true,
            ),
        )?;

        let scene_pass =
            graph.add_pass(RenderPassDescriptor::graphics("Scene Rendering").write(hdr))?;

        operations.insert(scene_pass, HdrGraphOperation::Scene { output: hdr });

        let mut final_output = hdr;

        if layout.bloom_enabled {
            let scale = 1.0 / layout.downsample_factor as f32;

            let descriptor = RenderResourceDescriptor::render_target(
                RenderResourceSize::relative(scale, scale),
                TextureFormat::Rgba16F,
                false,
            );

            let bright = graph.add_resource("Bright Extraction", descriptor)?;

            let extraction = graph.add_pass(
                RenderPassDescriptor::graphics("Bright Extraction")
                    .read(hdr)
                    .write(bright),
            )?;

            operations.insert(
                extraction,
                HdrGraphOperation::Extract {
                    input: hdr,
                    output: bright,
                },
            );

            let mut input = bright;

            for iteration in 0..layout.iterations {
                let horizontal =
                    graph.add_resource(format!("Blur Horizontal {iteration}"), descriptor)?;

                let horizontal_pass = graph.add_pass(
                    RenderPassDescriptor::graphics(format!("Horizontal Blur {iteration}"))
                        .read(input)
                        .write(horizontal),
                )?;

                operations.insert(
                    horizontal_pass,
                    HdrGraphOperation::Blur {
                        input,
                        output: horizontal,
                        horizontal: true,
                    },
                );

                let vertical =
                    graph.add_resource(format!("Blur Vertical {iteration}"), descriptor)?;

                let vertical_pass = graph.add_pass(
                    RenderPassDescriptor::graphics(format!("Vertical Blur {iteration}"))
                        .read(horizontal)
                        .write(vertical),
                )?;

                operations.insert(
                    vertical_pass,
                    HdrGraphOperation::Blur {
                        input: horizontal,
                        output: vertical,
                        horizontal: false,
                    },
                );

                input = vertical;
            }

            let composite = graph.add_resource(
                "Bloom Composite",
                RenderResourceDescriptor::render_target(
                    RenderResourceSize::full_resolution(),
                    TextureFormat::Rgba16F,
                    false,
                ),
            )?;

            let composite_pass = graph.add_pass(
                RenderPassDescriptor::graphics("Bloom Composite")
                    .read(hdr)
                    .read(input)
                    .write(composite),
            )?;

            operations.insert(
                composite_pass,
                HdrGraphOperation::Composite {
                    scene: hdr,
                    bloom: input,
                    output: composite,
                },
            );

            final_output = composite;
        }

        let presentation =
            graph.add_pass(RenderPassDescriptor::present("Presentation").read(final_output))?;

        operations.insert(
            presentation,
            HdrGraphOperation::Present {
                input: final_output,
            },
        );

        let compiled = RenderGraphCompiler::new().compile(&graph)?;

        Ok((graph, compiled, operations))
    }

    pub fn graph(&self) -> &RenderGraph {
        &self.graph
    }

    pub fn compiled(&self) -> &CompiledRenderGraph {
        &self.compiled
    }

    pub fn executor(&self) -> &RenderGpuExecutor {
        &self.executor
    }

    pub fn bloom_config(&self) -> BloomConfig {
        self.bloom.config()
    }

    pub fn hdr_config(&self) -> HdrConfig {
        self.tone_mapping.config()
    }

    pub fn set_hdr_config(&mut self, config: HdrConfig) -> RenderGraphResult<()> {
        self.tone_mapping.set_config(config)?;

        Ok(())
    }

    pub fn set_bloom_config(&mut self, config: BloomConfig) -> RenderGraphResult<()> {
        if !config.is_valid() {
            return Err(RenderGraphError::InvalidAllocation);
        }

        let layout = HdrGraphLayout::from_config(config);

        if layout != self.layout {
            let (graph, compiled, operations) = Self::build(layout)?;

            self.graph = graph;
            self.compiled = compiled;
            self.operations = operations;
            self.layout = layout;
        }

        self.bloom.set_config(config)?;

        Ok(())
    }

    pub fn render<F>(
        &mut self,
        ctx: &mut RenderContext<'_>,
        mut render_scene: F,
    ) -> RenderGraphResult<()>
    where
        F: FnMut(&mut RenderContext<'_>) -> crate::EngineResult<()>,
    {
        let operations = &self.operations;
        let bloom = &self.bloom;
        let tone_mapping = &self.tone_mapping;

        let external = RenderExternalResources::new();

        self.executor.execute(
            ctx,
            &self.graph,
            &self.compiled,
            &external,
            |ctx, pass, resources| {
                let operation = operations
                    .get(&pass.id())
                    .ok_or(RenderGraphError::PassNotFound(pass.id()))?;

                match *operation {
                    HdrGraphOperation::Scene { output } => {
                        let target = resources.render_target(output)?;

                        target.render(ctx, |ctx| {
                            ctx.clear();

                            render_scene(ctx)
                        })?;
                    }

                    HdrGraphOperation::Extract { input, output } => {
                        bloom.extract(
                            ctx,
                            resources.texture(input)?,
                            resources.render_target(output)?,
                        )?;
                    }

                    HdrGraphOperation::Blur {
                        input,
                        output,
                        horizontal,
                    } => {
                        bloom.blur(
                            ctx,
                            resources.texture(input)?,
                            resources.render_target(output)?,
                            horizontal,
                        )?;
                    }

                    HdrGraphOperation::Composite {
                        scene,
                        bloom: bloom_resource,
                        output,
                    } => {
                        bloom.composite(
                            ctx,
                            resources.texture(scene)?,
                            resources.texture(bloom_resource)?,
                            resources.render_target(output)?,
                        )?;
                    }

                    HdrGraphOperation::Present { input } => {
                        tone_mapping.present(ctx, resources.texture(input)?)?;
                    }
                }

                Ok(())
            },
        )
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> RenderGraphResult<()> {
        let executor = self.executor.destroy(ctx);

        let bloom = self.bloom.destroy(ctx).map_err(RenderGraphError::from);

        let tone_mapping = self
            .tone_mapping
            .destroy(ctx)
            .map_err(RenderGraphError::from);

        executor.and(bloom).and(tone_mapping)
    }
}
