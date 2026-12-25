use super::{BackendError, BackendResult};
use crate::{
    CompiledRenderGraph, CpuProfiler, RenderGraph, RenderGraphCompiler, RenderPassDescriptor,
    RenderPassKind, RenderResourceDescriptor, RenderResourceSize, TextureFormat,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GraphicsApi {
    #[default]
    Vulkan,
}
impl GraphicsApi {
    pub fn require(self) -> BackendResult<()> {
        let support = self.platform_support();
        if !support.compiled {
            return Err(BackendError(format!("{self:?} backend disabled")));
        }
        if support.window_systems.is_empty() {
            return Err(BackendError(format!(
                "{self:?} unavailable on {}",
                std::env::consts::OS
            )));
        }
        Ok(())
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct SubmissionStats {
    pub submissions: u64,
    pub dispatches: u64,
    pub draws: u64,
    pub blits: u64,
    pub buffer_bytes: usize,
    pub texture_bytes: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct ComputeStage<'a> {
    pub name: &'a str,
    pub shader: &'a str,
    pub workgroups: [u32; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct GraphicsStage<'a> {
    pub name: &'a str,
    pub fragment: &'a str,
}
#[derive(Clone, Copy, Debug)]
pub struct VertexStage<'a> {
    pub name: &'a str,
    pub shader: &'a str,
}
pub struct FrameProgram<'a> {
    pub compute: &'a str,
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub image_size: [u32; 2],
    pub buffer_bytes: usize,
    pub workgroups: [u32; 3],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTarget {
    pub size: RenderResourceSize,
    pub format: TextureFormat,
    pub writer: RenderPassKind,
    pub transfer_source: bool,
}
impl FrameTarget {
    pub fn bytes(self, width: u32, height: u32) -> BackendResult<u64> {
        let (w, h) = self
            .size
            .resolve(width, height)
            .ok_or_else(|| BackendError("Invalid graph target dimensions".into()))?;
        (u64::from(w) * u64::from(h))
            .checked_mul(self.format.bytes_per_pixel() as u64)
            .ok_or_else(|| BackendError("Graph target byte count overflow".into()))
    }
}
pub struct FramePlan {
    targets: Vec<FrameTarget>,
    slots: Vec<usize>,
    target_ids: Vec<crate::RenderResourceId>,
    scene_index: usize,
    compute_count: usize,
    graphics_count: usize,
    graph: RenderGraph,
    compiled: CompiledRenderGraph,
    groups: [u32; 3],
    inputs: Vec<[usize; 2]>,
}
impl FramePlan {
    pub fn new(desc: &FrameProgram<'_>) -> BackendResult<Self> {
        Self::from_graph(desc, desc.render_graph()?)
    }
    pub fn from_graph(desc: &FrameProgram<'_>, graph: RenderGraph) -> BackendResult<Self> {
        desc.validate()?;
        let compiled = RenderGraphCompiler::new().compile(&graph)?;
        let [w, h] = desc.image_size;
        let first = compiled
            .execution_order()
            .first()
            .and_then(|&id| graph.pass(id))
            .ok_or_else(|| BackendError("Missing initial frame pass".into()))?;
        let initial = first.kind().is_compute();
        let imported = |d: RenderResourceDescriptor| if initial { d } else { d.external() };
        let storage = graph.resources().find(|r| {
            r.descriptor()
                == imported(RenderResourceDescriptor::shader_storage_buffer(
                    desc.buffer_bytes,
                ))
        });
        let image = graph.resources().find(|r| {
            (!initial || first.writes_resource(r.id()))
                && r.descriptor()
                    == imported(RenderResourceDescriptor::texture(
                        RenderResourceSize::absolute(w, h),
                        TextureFormat::Rgba8,
                    ))
        });
        let (Some(storage), Some(image)) = (storage, image) else {
            return Err(BackendError(
                "Graph requires matching storage and RGBA8 resources".into(),
            ));
        };
        let mut targets = Vec::new();
        let mut sampled = Vec::new();
        let mut inputs = Vec::new();
        let mut scene = false;
        let mut scene_index = 0;
        let mut compute_count = 0;
        let mut graphics_count = 0;
        let mut outputs: Vec<FrameTarget> = Vec::new();
        for (index, &id) in compiled.execution_order().iter().enumerate() {
            let pass = graph.pass(id).unwrap();
            let invalid = || BackendError(format!("Unsupported frame pass {}", pass.name()));
            let kind = pass.kind();
            compute_count += usize::from(kind.is_compute());
            graphics_count += usize::from(kind.is_graphics());
            if !scene && kind.is_compute() {
                if index > 0
                    && pass.access_count() == 1
                    && pass.reads_resource(storage.id())
                    && pass.writes_resource(storage.id())
                {
                    continue;
                }
                if !pass.writes_resource(image.id())
                    || pass.reads_resource(image.id())
                    || !pass.writes_resource(storage.id())
                    || pass.access_count() != 2
                {
                    return Err(invalid());
                }
                continue;
            }
            if kind.is_present()
                || (!scene && !kind.is_graphics())
                || (!kind.is_graphics() && pass.access_count() != 2)
            {
                return Err(invalid());
            }
            let mut reads = pass.reads().filter(|&r| r != storage.id());
            if !scene {
                if reads.next() != Some(image.id()) || reads.next().is_some() {
                    return Err(invalid());
                }
                scene = true;
                scene_index = index;
            } else {
                let mut slot = |resource| -> BackendResult<usize> {
                    let i = targets
                        .iter()
                        .position(|&r| r == resource)
                        .ok_or_else(invalid)?;
                    sampled[i] = true;
                    Ok(i)
                };
                let first = slot(reads.next().ok_or_else(invalid)?)?;
                let second = reads.next().map(&mut slot).transpose()?.unwrap_or(first);
                if reads.next().is_some() {
                    return Err(invalid());
                }
                if !kind.is_graphics() && first != second {
                    return Err(invalid());
                }
                if kind.is_transfer() {
                    outputs[first].transfer_source = true;
                }
                inputs.push([first, second]);
            }
            if index + 1 == compiled.pass_count() {
                if !kind.is_graphics() || pass.write_count() != 0 {
                    return Err(invalid());
                }
            } else {
                let output = pass.writes().next().ok_or_else(invalid)?;
                if pass.write_count() != 1 || targets.contains(&output) {
                    return Err(invalid());
                }
                let descriptor = graph.resource(output).ok_or_else(invalid)?.descriptor();
                let (size, format) = match descriptor {
                    RenderResourceDescriptor::RenderTarget {
                        size, color_format, ..
                    } if kind.is_graphics() => (size, color_format),
                    RenderResourceDescriptor::Texture { size, format, .. }
                        if !kind.is_graphics() =>
                    {
                        (size, format)
                    }
                    _ => return Err(invalid()),
                };
                if descriptor.lifetime() != crate::RenderResourceLifetime::Transient
                    || format.is_depth()
                    || (kind.is_compute() && format != TextureFormat::Rgba8)
                {
                    return Err(invalid());
                }
                outputs.push(FrameTarget {
                    size,
                    format,
                    writer: kind,
                    transfer_source: pass.descriptor().history,
                });
                targets.push(output);
                sampled.push(false);
            }
        }
        if !scene || graph.resource_count() != 2 + targets.len() || sampled.contains(&false) {
            return Err(BackendError(
                "Expected connected graphics outputs and a final display pass".into(),
            ));
        }
        let mut slots = Vec::with_capacity(targets.len());
        let mut physical = std::collections::BTreeMap::new();
        for (i, &id) in targets.iter().enumerate() {
            let allocation = compiled
                .allocation_slot(id)
                .ok_or_else(|| BackendError("Missing compiled image allocation".into()))?;
            let key = (allocation, outputs[i].writer.is_compute());
            let slot = *physical.entry(key).or_insert(i);
            outputs[slot].transfer_source |= outputs[i].transfer_source;
            slots.push(slot);
        }
        Ok(Self {
            slots,
            target_ids: targets,
            graph,
            compiled,
            groups: desc.workgroups,
            targets: outputs,
            scene_index,
            compute_count,
            graphics_count,
            inputs,
        })
    }
    pub fn hdr(&self) -> bool {
        !self.inputs.is_empty()
    }
    pub fn compute_passes(&self) -> usize {
        self.compute_count
    }
    pub fn graphics_passes(&self) -> usize {
        self.graphics_count
    }
    pub fn scene_index(&self) -> usize {
        self.scene_index
    }
    pub fn transfer_passes(&self) -> usize {
        self.compiled.pass_count() - self.graphics_count - self.compute_count
    }
    pub fn targets(&self) -> &[FrameTarget] {
        &self.targets
    }
    pub fn target_slot(&self, index: usize) -> Option<usize> {
        self.slots.get(index).copied()
    }
    pub fn target_count(&self) -> usize {
        self.slots
            .iter()
            .enumerate()
            .filter(|(i, slot)| *i == **slot)
            .count()
    }
    pub fn descriptor(&self, index: usize) -> Option<&RenderPassDescriptor> {
        self.graph
            .pass(*self.compiled.execution_order().get(index)?)
            .map(|p| p.descriptor())
    }
    pub fn alpha_indirect(&self) -> Option<usize> {
        self.descriptor(self.scene_index)?.alpha_indirect
    }
    pub(crate) fn history_target(&self) -> Option<usize> {
        (0..self.targets.len()).find(|&i| {
            self.descriptor(self.scene_index + i)
                .is_some_and(|p| p.history)
        })
    }
    pub fn target_bytes(&self, width: u32, height: u32) -> BackendResult<u64> {
        let mut bytes = if let Some(i) = self.history_target() {
            self.targets[i].bytes(width, height)?
        } else {
            0
        };
        for (i, t) in self.targets.iter().enumerate() {
            if let Some([source, dest]) = self
                .descriptor(self.scene_index + i)
                .and_then(|p| p.transfer_regions())
            {
                let src = &self.targets[self.inputs[i - 1][0]];
                for (rect, target) in [(source, src), (dest, t)] {
                    let (w, h) = target
                        .size
                        .resolve(width, height)
                        .ok_or_else(|| BackendError("Invalid image dimensions".into()))?;
                    if !rect.fits(w, h) {
                        return Err(BackendError("Transfer region exceeds image bounds".into()));
                    }
                }
            }
            if self.slots[i] == i {
                bytes = bytes
                    .checked_add(t.bytes(width, height)?)
                    .ok_or_else(|| BackendError("Graph target memory overflow".into()))?;
            }
        }
        Ok(bytes)
    }
    pub fn intermediate_inputs(&self) -> &[[usize; 2]] {
        &self.inputs
    }
    pub fn pass_name(&self, index: usize) -> Option<&str> {
        self.graph
            .pass(*self.compiled.execution_order().get(index)?)
            .map(|p| p.name())
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ScenePasses {
    Forward(Option<usize>),
    Deferred,
    Ssao,
    Ssr,
    Taa,
    MotionBlur,
    DepthOfField,
    VolumetricLighting,
    GlobalIllumination,
}
fn hdr_descriptor() -> RenderResourceDescriptor {
    RenderResourceDescriptor::render_target(
        RenderResourceSize::FullResolution,
        TextureFormat::Rgba16F,
        true,
    )
}
impl<'a> FrameProgram<'a> {
    pub fn graphics(
        vertex: &'a str,
        fragment: &'a str,
        buffer_bytes: usize,
        image_size: [u32; 2],
    ) -> Self {
        Self {
            vertex,
            fragment,
            buffer_bytes,
            image_size,
            compute: "",
            workgroups: [1; 3],
        }
    }
    fn validate(&self) -> BackendResult<()> {
        let desc = self;
        let [w, h] = desc.image_size;
        if w == 0
            || h == 0
            || desc.buffer_bytes < 4
            || !desc.buffer_bytes.is_multiple_of(4)
            || desc.workgroups.contains(&0)
            || u64::from(w) * u64::from(h) > u64::MAX / 4
        {
            return Err(BackendError(
                "Invalid frame resources or dispatch dimensions".into(),
            ));
        }
        Ok(())
    }
    pub fn render_graph(&self) -> BackendResult<RenderGraph> {
        self.compute_graph(&[], false)
    }
    pub fn hdr_graph(&self) -> BackendResult<RenderGraph> {
        self.compute_graph(&[], true)
    }
    pub fn compute_graph(
        &self,
        additional: &[ComputeStage<'_>],
        hdr: bool,
    ) -> BackendResult<RenderGraph> {
        self.build_graph(additional, hdr, true, ScenePasses::Forward(None))
    }

    pub(crate) fn build_graph(
        &self,
        additional: &[ComputeStage<'_>],
        hdr: bool,
        write_image: bool,
        passes: ScenePasses,
    ) -> BackendResult<RenderGraph> {
        self.validate()?;
        let desc = self;
        let [w, h] = self.image_size;
        let mut graph = RenderGraph::new();
        let initial = !desc.compute.is_empty();
        if !initial && !additional.is_empty() {
            return Err(BackendError(
                "Initial compute shader required for a compute chain".into(),
            ));
        }
        let resource = |d: RenderResourceDescriptor| if initial { d } else { d.external() };
        let buffer = graph.add_resource(
            "Storage",
            resource(RenderResourceDescriptor::shader_storage_buffer(
                desc.buffer_bytes,
            )),
        )?;
        let texture = graph.add_resource(
            "Image",
            resource(RenderResourceDescriptor::texture(
                RenderResourceSize::absolute(w, h),
                TextureFormat::Rgba8,
            )),
        )?;
        if initial {
            graph.add_pass(
                RenderPassDescriptor::compute("Compute")
                    .write(buffer)
                    .write(texture),
            )?;
        }
        for stage in additional {
            if stage.workgroups.contains(&0) {
                return Err(BackendError("Invalid compute stage dimensions".into()));
            }
            let pass = RenderPassDescriptor::compute(stage.name).read_write(buffer);
            graph.add_pass(if write_image {
                pass.write(texture)
            } else {
                pass
            })?;
        }
        if hdr {
            let deferred = passes >= ScenePasses::Deferred;
            let mut target = graph.add_resource("HDR", hdr_descriptor())?;
            let mut scene =
                RenderPassDescriptor::graphics(if deferred { "Geometry" } else { "Scene" })
                    .read(texture)
                    .read(buffer);
            if let ScenePasses::Forward(Some(offset)) = passes {
                Draw::Indirect { offset }.validate(desc.buffer_bytes)?;
                scene.alpha_indirect = Some(offset);
            }
            if deferred {
                let gbuffer = graph.add_resource(
                    "GBuffer",
                    RenderResourceDescriptor::render_target(
                        RenderResourceSize::FullResolution,
                        TextureFormat::Rgba32F,
                        true,
                    ),
                )?;
                graph.add_pass(scene.write(gbuffer))?;
                let mut lighting = RenderPassDescriptor::graphics("Lighting").read(gbuffer);
                if passes >= ScenePasses::Ssao {
                    let visibility = graph.add_resource("AmbientVisibility", hdr_descriptor())?;
                    graph.add_pass(
                        RenderPassDescriptor::graphics("SSAO")
                            .read(gbuffer)
                            .read(buffer)
                            .write(visibility),
                    )?;
                    lighting = lighting.read(visibility);
                }
                graph.add_pass(lighting.read(buffer).write(target))?;
                if passes == ScenePasses::GlobalIllumination {
                    let indirect = graph.add_resource("IndirectHDR", hdr_descriptor())?;
                    graph.add_pass(
                        RenderPassDescriptor::graphics("DiffuseGI")
                            .read(gbuffer)
                            .read(target)
                            .read(buffer)
                            .write(indirect),
                    )?;
                    let combined = graph.add_resource("CombinedHDR", hdr_descriptor())?;
                    graph.add_pass(
                        RenderPassDescriptor::graphics("FilterGI")
                            .read(indirect)
                            .read(target)
                            .read(buffer)
                            .write(combined),
                    )?;
                    target = combined;
                }
                if passes >= ScenePasses::Ssr {
                    let reflected = graph.add_resource("ReflectedHDR", hdr_descriptor())?;
                    let reflections = graph.add_pass(
                        RenderPassDescriptor::graphics("SSR")
                            .read(gbuffer)
                            .read(target)
                            .read(buffer)
                            .write(reflected),
                    )?;
                    target = reflected;
                    let before_velocity = if passes >= ScenePasses::VolumetricLighting {
                        let scattered = graph.add_resource("ScatteredHDR", hdr_descriptor())?;
                        let pass = graph.add_pass(
                            RenderPassDescriptor::graphics("VolumetricLighting")
                                .read(gbuffer)
                                .read(target)
                                .read(buffer)
                                .write(scattered),
                        )?;
                        target = scattered;
                        pass
                    } else {
                        reflections
                    };
                    if passes >= ScenePasses::Taa {
                        let velocity = graph.add_resource("Velocity", hdr_descriptor())?;
                        graph.add_pass(
                            RenderPassDescriptor::graphics("Velocity")
                                .with_dependency(before_velocity)
                                .read(gbuffer)
                                .read(buffer)
                                .write(velocity),
                        )?;
                        let resolved = graph.add_resource("TemporalHDR", hdr_descriptor())?;
                        let mut pass = RenderPassDescriptor::graphics("TAA")
                            .read(velocity)
                            .read(target)
                            .read(buffer)
                            .write(resolved);
                        pass.history = true;
                        graph.add_pass(pass)?;
                        target = resolved;
                        if passes >= ScenePasses::MotionBlur {
                            let blurred = graph.add_resource("MotionHDR", hdr_descriptor())?;
                            graph.add_pass(
                                RenderPassDescriptor::graphics("MotionBlur")
                                    .read(velocity)
                                    .read(resolved)
                                    .read(buffer)
                                    .write(blurred),
                            )?;
                            target = blurred;
                            if passes >= ScenePasses::DepthOfField {
                                let coc = graph.add_resource("SignedCoC", hdr_descriptor())?;
                                graph.add_pass(
                                    RenderPassDescriptor::graphics("CircleOfConfusion")
                                        .read(gbuffer)
                                        .read(blurred)
                                        .read(buffer)
                                        .write(coc),
                                )?;
                                let focused = graph.add_resource("FocusedHDR", hdr_descriptor())?;
                                graph.add_pass(
                                    RenderPassDescriptor::graphics("DepthOfField")
                                        .read(coc)
                                        .read(buffer)
                                        .write(focused),
                                )?;
                                target = focused;
                            }
                        }
                    }
                }
            } else {
                graph.add_pass(scene.write(target))?;
            }
            graph.add_pass(
                RenderPassDescriptor::graphics("Composite")
                    .read(target)
                    .read(buffer),
            )?;
        } else {
            graph.add_pass(
                RenderPassDescriptor::graphics("Display")
                    .read(texture)
                    .read(buffer),
            )?;
        }
        Ok(graph)
    }
}
impl FramePlan {
    pub fn visualization(&self) -> crate::RenderGraphResult<crate::RenderGraphView<'_>> {
        let mut view = self.compiled.visualization(&self.graph)?;
        view.set_targets(
            self.target_ids
                .iter()
                .copied()
                .zip(self.slots.iter().copied()),
        );
        Ok(view)
    }
    pub fn compiled(&self) -> &CompiledRenderGraph {
        &self.compiled
    }
    pub fn workgroups(&self) -> [u32; 3] {
        self.groups
    }
    pub fn passes(&self) -> impl Iterator<Item = RenderPassKind> + '_ {
        self.compiled
            .execution_order()
            .iter()
            .map(|&id| self.graph.pass(id).unwrap().kind())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecoveryState {
    Ready,
    Suspended,
    RebuildPending,
    RecreateRequired,
}

pub trait GraphicsBackend {
    fn recovery_state(&self) -> RecoveryState {
        RecoveryState::Ready
    }
    fn diagnostics(&self, frame_budget: Option<std::time::Duration>) -> super::RuntimeDiagnostics {
        super::RuntimeDiagnostics::collect(self, frame_budget)
    }
    fn gpu_capture_status(&self) -> Option<super::GpuCaptureStatus> {
        None
    }
    fn request_gpu_capture(&mut self) -> BackendResult<()> {
        Err(super::capture::unavailable())
    }
    fn supports_debug_markers(&self) -> bool {
        false
    }
    fn begin_debug_group(&mut self, _label: &super::DebugLabel) -> BackendResult<()> {
        Err(super::markers::unavailable())
    }
    fn end_debug_group(&mut self) -> BackendResult<()> {
        Err(super::markers::unavailable())
    }
    fn insert_debug_marker(&mut self, _label: &super::DebugLabel) -> BackendResult<()> {
        Err(super::markers::unavailable())
    }
    fn api(&self) -> GraphicsApi;
    fn device(&self) -> crate::GraphicsDevice<'_>;
    fn profiler(&self) -> &CpuProfiler;
    fn statistics(&self) -> SubmissionStats;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameResources {
    pub storage: crate::ShaderStorageBufferId,
    pub texture: crate::TextureId,
}
pub enum FrameProgramResource {}
pub type FrameProgramId = crate::ResourceId<FrameProgramResource>;

pub trait GraphicsResourceBackend: GraphicsBackend {
    fn frame_plan(&self) -> Option<&FramePlan> {
        None
    }
    fn label_texture(&mut self, _id: crate::TextureId, _name: &str) -> BackendResult<()> {
        Err(super::markers::unavailable())
    }
    fn label_storage_buffer(
        &mut self,
        _id: crate::ShaderStorageBufferId,
        _name: &str,
    ) -> BackendResult<()> {
        Err(super::markers::unavailable())
    }
    fn retain_program(&mut self) -> BackendResult<FrameProgramId>;
    fn retained_program(&self) -> Option<FrameProgramId>;
    fn select_program(&mut self, id: FrameProgramId) -> BackendResult<()>;
    fn destroy_program(&mut self, id: FrameProgramId) -> BackendResult<()>;
    fn supports_sampled_texture(&self, _texture: &super::SampledTexture) -> bool {
        false
    }
    fn upload_sampled_texture(
        &mut self,
        _texture: &super::SampledTexture,
    ) -> BackendResult<crate::TextureId> {
        Err(BackendError("Sampled textures unavailable".into()))
    }
    fn bind_sampled_texture(&mut self, _id: Option<crate::TextureId>) -> BackendResult<()> {
        Err(BackendError("Sampled textures unavailable".into()))
    }
    fn create_texture_rgba8(&mut self, size: [u32; 2]) -> BackendResult<crate::TextureId>;
    fn write_texture_rgba8(&mut self, id: crate::TextureId, data: &[u8]) -> BackendResult<()>;
    fn read_texture_rgba8(&mut self, id: crate::TextureId, data: &mut [u8]) -> BackendResult<()>;
    fn swap_frame_texture(&mut self, id: crate::TextureId) -> BackendResult<()>;
    fn destroy_texture(&mut self, id: crate::TextureId) -> BackendResult<()>;
    fn create_storage_buffer(&mut self, size: usize)
    -> BackendResult<crate::ShaderStorageBufferId>;
    fn write_storage_buffer(
        &mut self,
        id: crate::ShaderStorageBufferId,
        data: &[u8],
    ) -> BackendResult<()>;
    fn read_storage_buffer(
        &mut self,
        id: crate::ShaderStorageBufferId,
        data: &mut [u8],
    ) -> BackendResult<()>;
    fn destroy_storage_buffer(&mut self, id: crate::ShaderStorageBufferId) -> BackendResult<()>;
    fn swap_frame_storage(&mut self, id: crate::ShaderStorageBufferId) -> BackendResult<()>;
    fn resources(&self) -> Option<FrameResources>;
    fn prepare(&mut self, program: &FrameProgram<'_>) -> BackendResult<()> {
        self.prepare_graph(program, program.render_graph()?)
    }
    fn prepare_graph(
        &mut self,
        program: &FrameProgram<'_>,
        graph: RenderGraph,
    ) -> BackendResult<()>;
    fn upload_storage_async(&mut self, data: &[u8]) -> BackendResult<()>;
    fn write_storage(&mut self, data: &[u8]) -> BackendResult<()>;
    fn read_storage(&mut self, data: &mut [u8]) -> BackendResult<()>;
    fn release(&mut self) -> BackendResult<()>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexFormat {
    U16,
    U32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Draw {
    IndexedIndirect {
        offset: usize,
        index_offset: usize,
        format: IndexFormat,
    },
    Direct {
        vertices: u32,
        instances: u32,
    },
    Indirect {
        offset: usize,
    },
}
impl Draw {
    pub fn validate(self, size: usize) -> BackendResult<()> {
        match self {
            Self::Direct {
                vertices,
                instances,
            } if vertices > 0 && instances > 0 => Ok(()),
            Self::IndexedIndirect {
                offset,
                index_offset,
                format,
            } => {
                let width = match format {
                    IndexFormat::U16 => 2,
                    IndexFormat::U32 => 4,
                };
                if !offset.is_multiple_of(4)
                    || offset.checked_add(20).is_none_or(|end| end > size)
                    || !index_offset.is_multiple_of(width)
                    || index_offset
                        .checked_add(width * 3)
                        .is_none_or(|end| end > size)
                {
                    return Err(BackendError("Invalid indexed indirect draw".into()));
                }
                Ok(())
            }
            Self::Indirect { offset }
                if offset.is_multiple_of(4)
                    && offset.checked_add(16).is_some_and(|end| end <= size) =>
            {
                Ok(())
            }
            _ => Err(BackendError("Invalid draw range".into())),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OcclusionResult {
    pub submission: u64,
    pub instance: u32,
    pub passed: bool,
}

pub trait RendererBackend: GraphicsResourceBackend {
    fn capabilities(&self) -> BackendResult<super::GraphicsCapabilities> {
        Err(BackendError("Graphics capability query unavailable".into()))
    }
    fn set_debug_draw(
        &mut self,
        _draw: &crate::DebugDraw,
        _view_projection: crate::Matrix4,
    ) -> BackendResult<()> {
        Err(BackendError("Debug drawing unavailable".into()))
    }
    fn supports_indexed_indirect(&self) -> bool {
        false
    }
    fn max_tessellation_level(&self) -> Option<u32> {
        None
    }
    fn prepare_displaced_patches(&mut self, _buffer_bytes: usize) -> BackendResult<()> {
        Err(BackendError(
            "Triangle patch tessellation is unsupported".into(),
        ))
    }
    fn query_instance(&mut self, _instance: u32) -> BackendResult<()> {
        Err(BackendError("Occlusion queries are unsupported".into()))
    }
    fn poll_occlusion(&mut self) -> BackendResult<Option<OcclusionResult>> {
        Err(BackendError("Occlusion queries are unsupported".into()))
    }

    fn prepare_render_graph(
        &mut self,
        program: &FrameProgram<'_>,
        graph: RenderGraph,
        additional: &[ComputeStage<'_>],
        graphics: &[GraphicsStage<'_>],
    ) -> BackendResult<()>;

    fn prepare_render_graph_with_vertices(
        &mut self,
        program: &FrameProgram<'_>,
        graph: RenderGraph,
        additional: &[ComputeStage<'_>],
        graphics: &[GraphicsStage<'_>],
        vertices: &[VertexStage<'_>],
    ) -> BackendResult<()> {
        if !vertices.is_empty() {
            return Err(BackendError(
                "Per-pass vertex shaders are unsupported".into(),
            ));
        }
        self.prepare_render_graph(program, graph, additional, graphics)
    }

    fn prepare_compute_chain(
        &mut self,
        program: &FrameProgram<'_>,
        additional: &[ComputeStage<'_>],
        composite: Option<&str>,
    ) -> BackendResult<()>;
    fn prepare_hdr(
        &mut self,
        program: &FrameProgram<'_>,
        graph: RenderGraph,
        composite: &str,
    ) -> BackendResult<()>;
    fn set_draw(&mut self, draw: Draw) -> BackendResult<()>;
    fn extent(&self) -> [u32; 2];
    fn submit(&mut self) -> BackendResult<bool>;
    fn submit_sample(&mut self) -> BackendResult<Option<[u8; 4]>>;
    fn submit_image(&mut self) -> BackendResult<Option<super::SampledTexture>> {
        Err(BackendError("Full frame readback unavailable".into()))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GeometryDraw, ImageRegion};

    #[test]
    fn draw_and_region_bounds_are_checked() {
        assert!(!ImageRegion::new(u32::MAX, 0, 1, 1).fits(u32::MAX, 1));
        assert!(!ImageRegion::new(0, 0, 1, 0).fits(1, 1));
        let mut draw = GeometryDraw {
            first_instance: u32::MAX,
            first_vertex: u32::MAX,
            ..GeometryDraw::new(1, 1)
        };
        assert!(draw.is_valid());
        assert!(
            !RenderPassDescriptor::compute("Invalid")
                .with_geometry(draw)
                .is_valid()
        );
        draw.vertices = 2;
        assert!(!draw.is_valid());
        draw.vertices = 1;
        draw.instances = 2;
        assert!(!draw.is_valid());
    }

    #[test]
    fn graphics_first_transfer_rechecks_relative_source_on_resize() {
        let program = FrameProgram::graphics("", "", 4, [1, 1]);
        let direct = FramePlan::from_graph(&program, program.render_graph().unwrap()).unwrap();
        assert_eq!((direct.compute_passes(), direct.graphics_passes()), (0, 1));
        let mut graph = program.hdr_graph().unwrap();
        graph
            .remove_pass(graph.find_pass("Composite").unwrap())
            .unwrap();
        let source = graph.find_resource("HDR").unwrap();
        let crop = graph
            .add_resource(
                "Crop",
                RenderResourceDescriptor::texture(
                    RenderResourceSize::absolute(8, 8),
                    TextureFormat::Rgba8,
                ),
            )
            .unwrap();
        graph
            .add_pass(
                RenderPassDescriptor::transfer("Partial")
                    .with_transfer_regions(
                        ImageRegion::new(8, 8, 8, 8),
                        ImageRegion::new(0, 0, 8, 8),
                    )
                    .read(source)
                    .write(crop),
            )
            .unwrap();
        graph
            .add_pass(RenderPassDescriptor::graphics("Display").read(crop))
            .unwrap();
        let plan = FramePlan::from_graph(&program, graph).unwrap();
        assert!(plan.target_bytes(16, 16).is_ok());
        assert!(plan.target_bytes(15, 16).is_err());
        assert!(plan.target_bytes(16, 15).is_err());
    }
    #[test]
    fn check_draw_ranges() {
        assert!(Draw::Indirect { offset: 4 }.validate(20).is_ok());
        for offset in [1, 8, usize::MAX - 3] {
            assert!(Draw::Indirect { offset }.validate(20).is_err());
        }
        assert!(
            Draw::Direct {
                vertices: 3,
                instances: 0
            }
            .validate(4)
            .is_err()
        );
    }
    #[test]
    fn unavailable_apis_fail() {
        assert_eq!(
            GraphicsApi::Vulkan.require().is_ok(),
            cfg!(feature = "vulkan")
                && !GraphicsApi::Vulkan
                    .platform_support()
                    .window_systems
                    .is_empty()
        );
    }
    #[test]
    fn mixed_passes_resolve_extents_and_dependencies() {
        let program = FrameProgram {
            compute: "@compute @workgroup_size(1) fn main() {}",
            vertex: "",
            fragment: "",
            image_size: [8, 4],
            buffer_bytes: 16,
            workgroups: [1; 3],
        };
        let build = |format| -> BackendResult<RenderGraph> {
            let mut graph = program.hdr_graph()?;
            graph.remove_pass(graph.find_pass("Composite").unwrap())?;
            let source = graph.find_resource("HDR").unwrap();
            graph.replace_resource_descriptor(
                source,
                RenderResourceDescriptor::render_target(
                    RenderResourceSize::half_resolution(),
                    TextureFormat::Rg16F,
                    true,
                ),
            )?;
            let copy = graph.add_resource(
                "Copy",
                RenderResourceDescriptor::texture(
                    RenderResourceSize::absolute(8, 4),
                    TextureFormat::Rgba8,
                ),
            )?;
            let filtered = graph.add_resource(
                "Filtered",
                RenderResourceDescriptor::texture(RenderResourceSize::quarter_resolution(), format),
            )?;
            graph.add_pass(
                RenderPassDescriptor::transfer("Blit")
                    .read(source)
                    .write(copy),
            )?;
            graph.add_pass(
                RenderPassDescriptor::compute("Filter")
                    .read(copy)
                    .write(filtered),
            )?;
            graph.add_pass(RenderPassDescriptor::graphics("Display").read(filtered))?;
            Ok(graph)
        };
        let plan = FramePlan::from_graph(&program, build(TextureFormat::Rgba8).unwrap()).unwrap();
        assert_eq!(plan.scene_index(), 1);
        assert_eq!(plan.graphics_passes(), 2);
        assert_eq!(plan.compute_passes(), 2);
        assert_eq!(plan.transfer_passes(), 1);
        assert!(plan.targets()[0].transfer_source);
        assert_eq!(
            plan.target_bytes(15, 9).unwrap(),
            8 * 5 * 4 + 8 * 4 * 4 + 4 * 3 * 4
        );
        assert_eq!(plan.intermediate_inputs(), &[[0, 0], [1, 1], [2, 2]]);
        assert!(FramePlan::from_graph(&program, build(TextureFormat::Rgba16F).unwrap()).is_err());
    }

    #[test]
    fn invalid_target_memory_is_rejected() {
        let target = FrameTarget {
            size: RenderResourceSize::absolute(u32::MAX, u32::MAX),
            format: TextureFormat::Rgba32F,
            writer: RenderPassKind::Graphics,
            transfer_source: false,
        };
        assert!(target.bytes(1, 1).is_err());
        assert!(
            FrameTarget {
                size: RenderResourceSize::relative(2., 2.),
                ..target
            }
            .bytes(u32::MAX, 1)
            .is_err()
        );
    }
    #[test]
    fn graph_tracks_branch_inputs_in_declared_order() {
        let program = FrameProgram {
            compute: "@compute @workgroup_size(1) fn main() {}",
            vertex: "",
            fragment: "",
            image_size: [1, 1],
            buffer_bytes: 4,
            workgroups: [1; 3],
        };
        let mut graph = program.hdr_graph().unwrap();
        graph
            .remove_pass(graph.find_pass("Composite").unwrap())
            .unwrap();
        let scene = graph.find_resource("HDR").unwrap();
        let left = graph.add_resource("Left", hdr_descriptor()).unwrap();
        let right = graph.add_resource("Right", hdr_descriptor()).unwrap();
        graph
            .add_pass(RenderPassDescriptor::graphics("A").read(scene).write(left))
            .unwrap();
        graph
            .add_pass(RenderPassDescriptor::graphics("B").read(scene).write(right))
            .unwrap();
        graph
            .add_pass(
                RenderPassDescriptor::graphics("Merge")
                    .read(right)
                    .read(left),
            )
            .unwrap();
        let plan = FramePlan::from_graph(&program, graph).unwrap();
        assert_eq!(plan.graphics_passes(), 4);
        assert_eq!(plan.compute_passes(), 1);
        assert_eq!(plan.pass_name(4), Some("Merge"));
        assert_eq!(plan.target_count(), 3);
        let report = plan.visualization().unwrap().to_dot();
        for slot in &plan.slots {
            assert!(report.contains(&format!("  T{slot}\"")));
        }
        let [first, second] = plan.intermediate_inputs()[2];
        assert_eq!(plan.pass_name(first + 1), Some("B"));
        assert_eq!(plan.pass_name(second + 1), Some("A"));
        assert_eq!(plan.intermediate_inputs()[..2], [[0, 0], [0, 0]]);
    }

    #[test]
    fn graph_rejects_orphan_targets_and_unsupported_fan_in() {
        let program = FrameProgram {
            compute: "@compute @workgroup_size(1) fn main() {}",
            vertex: "",
            fragment: "",
            image_size: [1, 1],
            buffer_bytes: 4,
            workgroups: [1; 3],
        };
        for count in [1, 3] {
            let mut graph = program.hdr_graph().unwrap();
            graph
                .remove_pass(graph.find_pass("Composite").unwrap())
                .unwrap();
            let scene = graph.find_resource("HDR").unwrap();
            let mut merge = RenderPassDescriptor::graphics("Merge");
            for i in 0..3 {
                let output = graph
                    .add_resource(format!("Output{i}"), hdr_descriptor())
                    .unwrap();
                graph
                    .add_pass(
                        RenderPassDescriptor::graphics(format!("Branch{i}"))
                            .read(scene)
                            .write(output),
                    )
                    .unwrap();
                if i < count {
                    merge = merge.read(output);
                }
            }
            graph.add_pass(merge).unwrap();
            assert!(FramePlan::from_graph(&program, graph).is_err());
        }
    }
    #[test]
    fn compute_precedes_display() {
        let desc = FrameProgram {
            compute: "@compute @workgroup_size(1) fn main() {}",
            vertex: "",
            fragment: "",
            image_size: [16, 16],
            buffer_bytes: 16,
            workgroups: [2, 2, 1],
        };
        let stage = ComputeStage {
            name: "Adjust",
            shader: "",
            workgroups: [4, 1, 1],
        };
        for hdr in [false, true] {
            let graph = desc.compute_graph(&[stage], hdr).unwrap();
            let plan = FramePlan::from_graph(&desc, graph).unwrap();
            assert_eq!(plan.compute_passes(), 2);
            assert_eq!(plan.hdr(), hdr);
            assert_eq!(plan.compiled().pass_barriers(1).unwrap().len(), 2);
        }
        assert!(
            desc.compute_graph(
                &[ComputeStage {
                    workgroups: [1, 0, 1],
                    ..stage
                }],
                false
            )
            .is_err()
        );
        let mut wrong = desc.render_graph().unwrap();
        wrong
            .add_resource("Unexpected", RenderResourceDescriptor::uniform_buffer(16))
            .unwrap();
        assert!(FramePlan::from_graph(&desc, wrong).is_err());
        let hdr = FramePlan::from_graph(&desc, desc.hdr_graph().unwrap()).unwrap();
        assert!(hdr.hdr());
        assert_eq!(hdr.compute_passes(), 1);
        assert_eq!(hdr.compiled().pass_count(), 3);
        let plan = FramePlan::new(&desc).unwrap();
        assert_eq!(
            plan.passes().collect::<Vec<_>>(),
            [RenderPassKind::Compute, RenderPassKind::Graphics]
        );
        assert_eq!(plan.compiled().pass_barriers(1).unwrap().len(), 2);
        assert!(
            FramePlan::new(&FrameProgram {
                buffer_bytes: 3,
                ..desc
            })
            .is_err()
        );
    }
}
