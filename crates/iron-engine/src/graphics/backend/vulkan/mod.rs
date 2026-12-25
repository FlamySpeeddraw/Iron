mod attachment;
mod cache;
mod commands;
mod managed;
mod markers;
mod storage;
mod texture;
mod upload;

mod debug;
mod device;
mod diagnostics;
mod error;
mod graph_targets;
mod inspector;
mod metrics;
mod occlusion;
mod pipeline;
mod program;
mod readback;
use readback::Readback;
mod recovery;
mod reload;
#[cfg(windows)]
mod renderdoc;
mod resources;
mod shader_inspector;
mod swapchain;
mod target_commands;
use super::{
    BackendError, BackendResult, FramePlan, FrameProgram, GraphicsApi, GraphicsBackend,
    GraphicsResourceBackend, RendererBackend, SubmissionStats,
};
use crate::CpuProfiler;
use ash::vk;
use commands::Commands;
use device::{Device, Surface};
use pipeline::Pipelines;
use resources::Resources;
use std::rc::Rc;
use swapchain::Swapchain;

struct Program {
    retained: Option<super::FrameProgramId>,
    generation: u64,
    pipeline_entry: Rc<cache::Entry>,
    targets: graph_targets::GraphTargets,
    resources: Resources,
    debug: Option<debug::Overlay>,
    plan: FramePlan,
    pass_labels: Vec<crate::DebugLabel>,
    timings: Vec<metrics::Timing>,
    extra_groups: Vec<[u32; 3]>,
    draw: super::Draw,
    query: Option<occlusion::Query>,
    probe: Option<u32>,
    first_vertex: u32,
    first_instance: u32,
}

impl Program {
    fn resource_count(&self) -> usize {
        4 + self.targets.count() + 2 * usize::from(self.debug.is_some())
    }
    fn has_debug_draw(&self) -> bool {
        self.debug.as_ref().is_some_and(|debug| debug.vertices > 0)
    }
    fn dispatch(&self, index: usize) -> [u32; 3] {
        if self.plan.scene_index() == 0 {
            self.extra_groups[index]
        } else if self.extra_groups.is_empty() || index == 0 {
            self.plan.workgroups()
        } else {
            self.extra_groups[index - 1]
        }
    }
}
pub struct VulkanBackend {
    debug_groups: usize,
    program: Option<Program>,
    retired: Option<Program>,
    saved: std::collections::HashMap<super::FrameProgramId, Program>,
    budget: Option<crate::ResourceBudget>,
    cache: cache::PipelineCache,
    owner: crate::graphics::RendererId,
    generation: u64,
    buffers: std::collections::HashMap<crate::ShaderStorageBufferId, resources::Storage>,
    next_texture: u64,
    textures: std::collections::HashMap<crate::TextureId, texture::Texture>,
    next_buffer: u64,
    upload: Option<upload::Pending>,
    commands: Commands,
    chain: Swapchain,
    device: Rc<Device>,
    window_system: super::WindowSystem,
    title: String,
    validation_requested: bool,
    window: glfw::PWindow,
    events: glfw::GlfwReceiver<(f64, glfw::WindowEvent)>,
    glfw: glfw::Glfw,
    input: crate::InputManager,
    cursor: crate::CursorMode,
    overlay: crate::PerformanceOverlay,
    previous_frame: Option<std::time::Instant>,
    frame_interval: Option<std::time::Duration>,
    profiler: CpuProfiler,
    stats: SubmissionStats,
    metrics: metrics::Metrics,
    vsync: bool,
    rebuild: bool,
    failure: Option<String>,
    #[cfg(windows)]
    capture: Option<renderdoc::RenderDoc>,
    asynchronous_uploads: bool,
    clear_color: [f32; 4],
}
impl VulkanBackend {
    pub fn new(width: u32, height: u32, title: &str, vsync: bool) -> BackendResult<Self> {
        Self::with_validation(width, height, title, vsync, cfg!(debug_assertions))
    }
    pub fn with_validation(
        width: u32,
        height: u32,
        title: &str,
        vsync: bool,
        debug: bool,
    ) -> BackendResult<Self> {
        GraphicsApi::Vulkan.require()?;
        let glfw = glfw::init_no_callbacks().map_err(|e| BackendError(e.to_string()))?;
        Self::from_glfw(glfw, width, height, title, vsync, debug)
    }
    fn from_glfw(
        mut glfw: glfw::Glfw,
        width: u32,
        height: u32,
        title: &str,
        vsync: bool,
        debug: bool,
    ) -> BackendResult<Self> {
        if width == 0
            || height == 0
            || width > i32::MAX as u32
            || height > i32::MAX as u32
            || title.contains('\0')
        {
            return Err(BackendError("Invalid window configuration".into()));
        }

        let window_system = super::WindowSystem::try_from(glfw.get_platform())?;
        if !GraphicsApi::Vulkan
            .platform_support()
            .window_systems
            .contains(&window_system)
        {
            return Err(BackendError(format!(
                "Vulkan surface unavailable for {window_system:?}"
            )));
        }
        if !glfw.vulkan_supported() {
            return Err(BackendError("Vulkan unavailable".into()));
        }
        glfw.default_window_hints();
        glfw.window_hint(glfw::WindowHint::ClientApi(glfw::ClientApiHint::NoApi));
        let created = glfw.create_window(width, height, title, glfw::WindowMode::Windowed);
        glfw.default_window_hints();
        let (mut window, events) =
            created.ok_or_else(|| BackendError("GLFW window creation failed".into()))?;
        window.set_all_polling(true);
        let mut input = crate::InputManager::new();
        input.process_focus(window.is_focused());
        let (x, y) = window.get_cursor_pos();
        input.process_cursor_position(crate::Vector2::new(x as f32, y as f32));
        let device = Rc::new(Device::new(Surface::new(&glfw, &window, debug)?)?);
        if device.markers.is_some() {
            device.name(device.queue, c"Iron graphics queue")?;
        }
        let commands = Commands::new(device.clone())?;
        let chain = Swapchain::new(device.clone(), vk::Extent2D { width, height }, vsync, None)?;
        Ok(Self {
            #[cfg(windows)]
            capture: renderdoc::RenderDoc::attached(),
            program: None,
            debug_groups: 0,
            retired: None,
            saved: Default::default(),
            budget: None,
            cache: cache::PipelineCache::default(),
            owner: crate::graphics::RendererId::new(),
            generation: 0,
            buffers: Default::default(),
            next_texture: 0,
            textures: Default::default(),
            next_buffer: 0,
            upload: None,
            commands,
            chain,
            device,
            window_system,
            title: title.into(),
            validation_requested: debug,
            window,
            events,
            glfw,
            input,
            cursor: crate::CursorMode::Normal,
            overlay: Default::default(),
            previous_frame: None,
            frame_interval: None,
            profiler: CpuProfiler::new(),
            stats: SubmissionStats::default(),
            metrics: metrics::Metrics::default(),
            vsync,
            rebuild: false,
            failure: None,
            asynchronous_uploads: false,
            clear_color: [0., 0., 0., 1.],
        })
    }
    pub fn upload_complete(&self) -> BackendResult<bool> {
        if self.failure.is_some() {
            return Err(BackendError("Backend requires recreation".into()));
        }
        if !self.metrics.transfer_pending {
            return Ok(true);
        }
        Ok(unsafe { self.device.raw.get_fence_status(self.commands.done) }?)
    }
    pub fn set_resource_budget(&mut self, budget: Option<crate::ResourceBudget>) {
        self.budget = budget;
    }
    pub fn release_deferred(&mut self) -> BackendResult<()> {
        self.active()?;
        if self.metrics.pending.is_some() || self.metrics.transfer_pending {
            self.retired = self.program.take();
        } else {
            self.program.take();
            self.stats.buffer_bytes = 0;
            self.stats.texture_bytes = 0;
        }
        Ok(())
    }
    pub fn pipeline_cache_hits(&self) -> u64 {
        self.cache.hits
    }
    pub fn clear_pipeline_cache(&mut self) {
        self.cache = cache::PipelineCache::default();
    }
    pub fn validation_enabled(&self) -> bool {
        self.device.surface.validation_enabled
    }
    pub fn window_system(&self) -> super::WindowSystem {
        self.window_system
    }
    pub fn device_name(&self) -> &str {
        &self.device.name
    }
    fn check_target_extent(&self, width: u32, height: u32) -> BackendResult<()> {
        if width == 0
            || height == 0
            || (width == self.chain.size.width && height == self.chain.size.height)
        {
            return Ok(());
        }
        let mut current = 0u64;
        let mut next = 0u64;
        for p in self.program.iter().chain(self.saved.values()) {
            current = current.saturating_add(p.targets.bytes);
            next = next.saturating_add(graph_targets::GraphTargets::estimate(
                &p.plan,
                vk::Extent2D { width, height },
            )?);
        }
        let growth = next.saturating_sub(current);
        if let Some(budget) = self.budget
            && growth > 0
            && !budget.can_allocate(self.device().resource_statistics(), growth)
        {
            return Err(BackendError(
                "Resized graph targets exceed the resource budget".into(),
            ));
        }
        Ok(())
    }
    pub fn resize(&mut self, width: i32, height: i32) -> BackendResult<()> {
        if width <= 0 || height <= 0 {
            return Err(BackendError("Invalid window extent".into()));
        }
        self.check_target_extent(width as u32, height as u32)?;
        self.window.set_size(width, height);
        self.rebuild = true;
        Ok(())
    }
    pub fn set_vsync(&mut self, enabled: bool) {
        self.rebuild |= enabled != self.vsync;
        self.vsync = enabled;
    }
    pub fn input(&self) -> &crate::InputManager {
        &self.input
    }
    pub fn set_cursor_mode(&mut self, mode: crate::CursorMode) {
        crate::platform::cursor(&mut self.window, &mut self.input, &mut self.cursor, mode)
    }
    pub fn performance_overlay(&mut self) -> &mut crate::PerformanceOverlay {
        &mut self.overlay
    }
    pub fn poll_events(&mut self) -> bool {
        self.input.begin_frame();
        self.glfw.poll_events();
        crate::platform::process(&self.events, &mut self.input);
        !self.window.should_close()
    }
    fn active(&self) -> BackendResult<&Program> {
        if self.failure.is_some() {
            return Err(BackendError(
                "Vulkan submission failed, recreate backend".into(),
            ));
        }
        self.program
            .as_ref()
            .ok_or_else(|| BackendError("No frame program".into()))
    }
    fn begin_frame(&mut self, capture: bool) -> BackendResult<Option<std::time::Instant>> {
        let (width, height) = self.window.get_framebuffer_size();
        if width <= 0 || height <= 0 {
            return Ok(None);
        }
        let requested = vk::Extent2D {
            width: width as u32,
            height: height as u32,
        };
        let started = std::time::Instant::now();
        self.wait_for_submission()?;
        if !self.ensure_presentation(requested)? {
            return Ok(None);
        }
        if capture && !self.chain.capture {
            return Err(BackendError(
                "Swapchain does not support UNORM pixel readback".into(),
            ));
        }
        Ok(Some(started))
    }
    fn finish_frame(
        &mut self,
        capture: Readback,
        started: std::time::Instant,
    ) -> BackendResult<bool> {
        let result = self.present_frame(capture, started);
        if let Err(error) = &result {
            self.failure = Some(error.to_string());
        }
        result
    }
    fn present_frame(
        &mut self,
        capture: Readback,
        started: std::time::Instant,
    ) -> BackendResult<bool> {
        let device = &self.device;
        unsafe {
            let (index, suboptimal) = match device.swap.acquire_next_image(
                self.chain.handle,
                u64::MAX,
                self.commands.acquired,
                vk::Fence::null(),
            ) {
                Ok(pair) => pair,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.rebuild = true;
                    return Ok(false);
                }
                Err(error) => return Err(error.into()),
            };
            self.commands.record(
                self.active()?,
                &self.chain,
                index as usize,
                capture,
                self.clear_color,
            )?;
            let signal = [self.chain.rendered[index as usize]];
            let buffers = [self.commands.buffer];
            let wait = [self.commands.acquired];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait)
                .wait_dst_stage_mask(&[vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT])
                .command_buffers(&buffers)
                .signal_semaphores(&signal);
            device.raw.reset_fences(&[self.commands.done])?;
            device
                .raw
                .queue_submit(device.queue, &[submit], self.commands.done)?;
            self.program.as_mut().unwrap().resources.texture.initialized = true;
            self.stats.submissions += 1;
            let program = self.program.as_mut().unwrap();
            program.targets.history_ready = true;
            let probe = program.probe.take();
            if let Some(instance) = probe {
                program
                    .query
                    .as_mut()
                    .unwrap()
                    .submitted(self.stats.submissions, instance);
            }
            let dispatches = self.active()?.plan.compute_passes();
            self.stats.dispatches += dispatches as u64;
            let post_count = self.active()?.plan.graphics_passes() - 1;
            self.stats.blits += self.active()?.plan.transfer_passes() as u64;
            self.stats.draws +=
                1 + post_count as u64 + u64::from(self.active()?.plan.alpha_indirect().is_some());
            let mut snapshot = crate::PerformanceSnapshot::default();
            snapshot.frame.frame_index = self.stats.submissions;
            snapshot.frame.cpu_time = started.elapsed();
            match self.active()?.draw {
                super::Draw::Direct {
                    vertices,
                    instances,
                } if probe.is_some() => {
                    let index = probe.unwrap();
                    for count in [index, 1, instances - index - 1] {
                        if count > 0 {
                            snapshot
                                .drawing
                                .record_instanced_draw(vertices.into(), count.into());
                        }
                    }
                    self.stats.draws += u64::from(index > 0) + u64::from(index + 1 < instances);
                }
                super::Draw::Direct {
                    vertices,
                    instances: 1,
                } => snapshot.drawing.record_draw(vertices.into()),
                super::Draw::Direct {
                    vertices,
                    instances,
                } => snapshot
                    .drawing
                    .record_instanced_draw(vertices.into(), instances.into()),
                draw @ (super::Draw::Indirect { .. } | super::Draw::IndexedIndirect { .. }) => {
                    self.metrics.pending_draw = Some(draw)
                }
            }
            self.metrics.pending_debug = self.active()?.has_debug_draw();
            if let Some(debug) = self.program.as_mut().unwrap().debug.as_mut()
                && debug.vertices > 0
            {
                self.stats.draws += 1;
                snapshot
                    .drawing
                    .record_line_draw(u64::from(debug.vertices / 2));
                debug.vertices = 0;
            }
            let plan = &self.active()?.plan;
            for (i, kind) in plan.passes().enumerate().skip(plan.scene_index() + 1) {
                if kind.is_graphics() {
                    if let Some(draw) = plan.descriptor(i).unwrap().geometry() {
                        snapshot
                            .drawing
                            .record_instanced_draw(draw.vertices.into(), draw.instances.into());
                    } else {
                        snapshot.drawing.record_draw(3);
                    }
                }
            }
            for i in 0..dispatches {
                let [x, y, z] = self.active()?.dispatch(i);
                snapshot.drawing.record_compute_dispatch(x, y, z);
            }
            snapshot.resources.memory = self.device().resource_statistics();
            let presenting = std::time::Instant::now();
            let chains = [self.chain.handle];
            let indices = [index];
            let present = vk::PresentInfoKHR::default()
                .wait_semaphores(&signal)
                .swapchains(&chains)
                .image_indices(&indices);
            let result = device.swap.queue_present(device.queue, &present);
            snapshot.frame.frame_time = started.elapsed();
            snapshot.frame.presentation_time = Some(presenting.elapsed());
            self.frame_interval = self
                .previous_frame
                .replace(started)
                .map(|previous| started.duration_since(previous));
            self.metrics.pending = Some(snapshot);
            match result {
                Ok(changed) => self.rebuild = changed || suboptimal,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.rebuild = true;
                    return Ok(false);
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(true)
    }
}
impl GraphicsBackend for VulkanBackend {
    fn recovery_state(&self) -> super::RecoveryState {
        let (width, height) = self.window.get_framebuffer_size();
        recovery::state(
            self.failure.is_some(),
            [width, height],
            self.chain.size,
            self.rebuild || self.chain.retired,
        )
    }
    fn diagnostics(&self, frame_budget: Option<std::time::Duration>) -> super::RuntimeDiagnostics {
        let mut report = super::RuntimeDiagnostics::collect(self, frame_budget);
        self.add_diagnostics(&mut report);
        report
    }
    #[cfg(windows)]
    fn gpu_capture_status(&self) -> Option<super::GpuCaptureStatus> {
        self.capture.as_ref().map(renderdoc::RenderDoc::status)
    }
    #[cfg(windows)]
    fn request_gpu_capture(&mut self) -> BackendResult<()> {
        let capture = self
            .capture
            .as_ref()
            .ok_or_else(super::capture::unavailable)?;
        self.active()?;
        capture.request()
    }
    fn supports_debug_markers(&self) -> bool {
        self.device.markers.is_some()
    }
    fn begin_debug_group(&mut self, label: &crate::DebugLabel) -> BackendResult<()> {
        let depth = self
            .debug_groups
            .checked_add(1)
            .ok_or_else(|| BackendError("Debug group depth overflow".into()))?;
        let markers = self.device.debug_utils()?;
        unsafe { markers.queue_begin_debug_utils_label(self.device.queue, &markers::native(label)) }
        self.debug_groups = depth;
        Ok(())
    }
    fn end_debug_group(&mut self) -> BackendResult<()> {
        let markers = self.device.debug_utils()?;
        let depth = self
            .debug_groups
            .checked_sub(1)
            .ok_or_else(|| BackendError("No open debug group".into()))?;
        unsafe { markers.queue_end_debug_utils_label(self.device.queue) }
        self.debug_groups = depth;
        Ok(())
    }
    fn insert_debug_marker(&mut self, label: &crate::DebugLabel) -> BackendResult<()> {
        let markers = self.device.debug_utils()?;
        unsafe {
            markers.queue_insert_debug_utils_label(self.device.queue, &markers::native(label))
        }
        Ok(())
    }
    fn device(&self) -> crate::GraphicsDevice<'_> {
        self.device()
    }
    fn api(&self) -> GraphicsApi {
        GraphicsApi::Vulkan
    }
    fn profiler(&self) -> &CpuProfiler {
        &self.profiler
    }
    fn statistics(&self) -> SubmissionStats {
        self.stats
    }
}
impl GraphicsResourceBackend for VulkanBackend {
    fn frame_plan(&self) -> Option<&FramePlan> {
        self.program.as_ref().map(|p| &p.plan)
    }
    fn label_texture(&mut self, id: crate::TextureId, name: &str) -> BackendResult<()> {
        self.name_texture(id, name)
    }
    fn label_storage_buffer(
        &mut self,
        id: crate::ShaderStorageBufferId,
        name: &str,
    ) -> BackendResult<()> {
        self.name_storage(id, name)
    }
    fn retain_program(&mut self) -> BackendResult<super::FrameProgramId> {
        self.active()?;
        let program = self.program.as_mut().unwrap();
        Ok(*program
            .retained
            .get_or_insert_with(|| crate::ResourceId::new(self.owner, 0, program.generation)))
    }
    fn retained_program(&self) -> Option<super::FrameProgramId> {
        self.program.as_ref()?.retained
    }
    fn select_program(&mut self, id: super::FrameProgramId) -> BackendResult<()> {
        self.activate_saved(id)
    }
    fn destroy_program(&mut self, id: super::FrameProgramId) -> BackendResult<()> {
        if self.retained_program() == Some(id) {
            return self.release();
        }
        self.saved
            .remove(&id)
            .map(drop)
            .ok_or_else(|| BackendError("Unknown frame program".into()))
    }

    fn supports_sampled_texture(&self, texture: &crate::SampledTexture) -> bool {
        self.supports_image(texture)
    }
    fn upload_sampled_texture(
        &mut self,
        texture: &crate::SampledTexture,
    ) -> BackendResult<crate::TextureId> {
        if !self.supports_image(texture) {
            return Err(BackendError("Unsupported sampled image".into()));
        }
        let id = self.allocate_image(texture.size(), Some(texture))?;
        if let Err(e) = self.transfer_texture(id, texture::Transfer::Sampled(texture.data())) {
            self.textures.remove(&id);
            return Err(e);
        }
        Ok(id)
    }
    fn bind_sampled_texture(&mut self, id: Option<crate::TextureId>) -> BackendResult<()> {
        self.active()?;
        let binding = match id {
            Some(id) => Some((
                id,
                self.textures
                    .get(&id)
                    .filter(|t| t.initialized && t.sampled.is_some())
                    .ok_or_else(|| BackendError("Unknown sampled texture".into()))?
                    .view,
            )),
            None => None,
        };
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| BackendError("Resource generation overflow".into()))?;
        self.wait_for_submission()?;
        let program = self.program.as_mut().unwrap();
        program.resources.bind_sampled(binding);
        program.generation = generation;
        self.generation = generation;
        Ok(())
    }
    fn create_texture_rgba8(&mut self, size: [u32; 2]) -> BackendResult<crate::TextureId> {
        self.allocate_texture(size)
    }
    fn write_texture_rgba8(&mut self, id: crate::TextureId, data: &[u8]) -> BackendResult<()> {
        self.transfer_texture(id, texture::Transfer::Upload(data))
    }
    fn read_texture_rgba8(&mut self, id: crate::TextureId, data: &mut [u8]) -> BackendResult<()> {
        self.transfer_texture(id, texture::Transfer::Read(data))
    }
    fn swap_frame_texture(&mut self, id: crate::TextureId) -> BackendResult<()> {
        self.exchange_texture(id)
    }
    fn destroy_texture(&mut self, id: crate::TextureId) -> BackendResult<()> {
        if super::UploadBackend::texture_bound(self, id) {
            return Err(BackendError("Sampled texture still bound".into()));
        }
        self.textures
            .remove(&id)
            .map(drop)
            .ok_or_else(|| BackendError("Unknown texture".into()))
    }
    fn create_storage_buffer(
        &mut self,
        size: usize,
    ) -> BackendResult<crate::ShaderStorageBufferId> {
        self.allocate_storage(size)
    }
    fn write_storage_buffer(
        &mut self,
        id: crate::ShaderStorageBufferId,
        data: &[u8],
    ) -> BackendResult<()> {
        self.buffers
            .get(&id)
            .ok_or_else(|| BackendError("Unknown storage buffer".into()))?
            .mapped(data.len(), |ptr| unsafe {
                std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len())
            })
    }
    fn read_storage_buffer(
        &mut self,
        id: crate::ShaderStorageBufferId,
        data: &mut [u8],
    ) -> BackendResult<()> {
        self.buffers
            .get(&id)
            .ok_or_else(|| BackendError("Unknown storage buffer".into()))?
            .mapped(data.len(), |ptr| unsafe {
                std::ptr::copy_nonoverlapping(ptr, data.as_mut_ptr(), data.len())
            })
    }
    fn destroy_storage_buffer(&mut self, id: crate::ShaderStorageBufferId) -> BackendResult<()> {
        self.buffers
            .remove(&id)
            .map(drop)
            .ok_or_else(|| BackendError("Unknown storage buffer".into()))
    }
    fn swap_frame_storage(&mut self, id: crate::ShaderStorageBufferId) -> BackendResult<()> {
        self.exchange_storage(id)
    }

    fn resources(&self) -> Option<super::FrameResources> {
        let generation = self.program.as_ref()?.generation;
        Some(super::FrameResources {
            storage: crate::ResourceId::new(self.owner, 0, generation),
            texture: crate::ResourceId::new(self.owner, 0, generation),
        })
    }
    fn prepare_graph(
        &mut self,
        desc: &FrameProgram<'_>,
        graph: crate::RenderGraph,
    ) -> BackendResult<()> {
        self.prepare_program(desc, FramePlan::from_graph(desc, graph)?, &[], &[], false)
    }
    fn upload_storage_async(&mut self, data: &[u8]) -> BackendResult<()> {
        let storage = &self.active()?.resources.storage;
        if data.is_empty() || data.len() > storage.size || !data.len().is_multiple_of(4) {
            return Err(BackendError("Invalid asynchronous upload range".into()));
        }
        let target = storage.buffer;
        self.wait_for_submission()?;
        let result = self.commands.upload(target, data);
        self.failure = result.as_ref().err().map(ToString::to_string);
        if result.is_ok() {
            self.metrics.transfer_pending = true;
        }
        result
    }
    fn write_storage(&mut self, data: &[u8]) -> BackendResult<()> {
        if self.asynchronous_uploads && data.len().is_multiple_of(4) {
            return self.upload_storage_async(data);
        }
        self.wait_for_submission()?;
        let p = self.active()?;
        p.resources.storage.mapped(data.len(), |ptr| unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len())
        })
    }
    fn read_storage(&mut self, data: &mut [u8]) -> BackendResult<()> {
        self.wait_for_submission()?;
        let p = self.active()?;
        p.resources.storage.mapped(data.len(), |ptr| unsafe {
            std::ptr::copy_nonoverlapping(ptr, data.as_mut_ptr(), data.len())
        })
    }
    fn release(&mut self) -> BackendResult<()> {
        if self.failure.is_none() {
            self.wait_for_submission()?;
        }
        unsafe { self.device.raw.device_wait_idle() }?;
        self.program.take();
        self.retired.take();
        self.stats.buffer_bytes = 0;
        self.stats.texture_bytes = 0;
        Ok(())
    }
}
impl RendererBackend for VulkanBackend {
    fn capabilities(&self) -> BackendResult<crate::GraphicsCapabilities> {
        if self.failure.is_some() {
            return Err(BackendError("Backend requires recreation".into()));
        }
        let screen = self.chain.size;
        let limits = &self.device.limits;
        Ok(crate::GraphicsCapabilities {
            extent: [screen.width, screen.height],
            targets: graph_targets::target_support(&self.device, screen)?,
            max_storage_bytes: limits.max_storage_buffer_range.into(),
            max_texture_size: limits.max_image_dimension2_d,
            max_compute_groups: limits.max_compute_work_group_count,
            max_tessellation_level: self.max_tessellation_level(),
            indexed_indirect: self.supports_indexed_indirect(),
            bc_compression: self.device.bc,
            gpu_timestamps: self.device.timestamp_bits > 0,
            pixel_readback: self.chain.capture,
            debug_markers: self.supports_debug_markers(),
            gpu_capture: self.gpu_capture_status().is_some(),
        })
    }
    fn supports_indexed_indirect(&self) -> bool {
        true
    }
    fn max_tessellation_level(&self) -> Option<u32> {
        self.device
            .tessellation
            .then_some(self.device.limits.max_tessellation_generation_level)
    }
    fn prepare_displaced_patches(&mut self, buffer_bytes: usize) -> BackendResult<()> {
        if !self.device.tessellation {
            return Err(BackendError(
                "Vulkan triangle tessellation unavailable".into(),
            ));
        }
        if buffer_bytes < 96 + 96 + 16 || !buffer_bytes.is_multiple_of(16) {
            return Err(BackendError("Invalid patch storage size".into()));
        }
        let desc = FrameProgram {
            compute: "",
            vertex: include_str!("patch_vertex.wgsl"),
            fragment: include_str!("patch_fragment.wgsl"),
            buffer_bytes,
            image_size: [1, 1],
            workgroups: [1; 3],
        };
        self.prepare_program(
            &desc,
            FramePlan::from_graph(&desc, desc.render_graph()?)?,
            &[],
            &[],
            true,
        )
    }
    fn prepare_render_graph(
        &mut self,
        desc: &FrameProgram<'_>,
        graph: crate::RenderGraph,
        additional: &[super::ComputeStage<'_>],
        graphics: &[super::GraphicsStage<'_>],
    ) -> BackendResult<()> {
        self.prepare_render_graph_with_vertices(desc, graph, additional, graphics, &[])
    }
    fn prepare_render_graph_with_vertices(
        &mut self,
        desc: &FrameProgram<'_>,
        graph: crate::RenderGraph,
        additional: &[super::ComputeStage<'_>],
        graphics: &[super::GraphicsStage<'_>],
        vertices: &[super::VertexStage<'_>],
    ) -> BackendResult<()> {
        let plan = FramePlan::from_graph(desc, graph)?;
        if additional.len() + usize::from(plan.scene_index() > 0) != plan.compute_passes()
            || graphics.len() + 1 != plan.graphics_passes()
        {
            return Err(BackendError("Graph shader count mismatch".into()));
        }
        let compute = plan
            .passes()
            .enumerate()
            .skip(1)
            .filter(|(_, kind)| kind.is_compute())
            .map(|(i, _)| {
                let name = plan.pass_name(i).unwrap();
                additional
                    .iter()
                    .find(|stage| stage.name == name)
                    .copied()
                    .ok_or_else(|| BackendError(format!("Missing compute shader for {name}")))
            })
            .collect::<BackendResult<Vec<_>>>()?;
        for (index, vertex) in vertices.iter().enumerate() {
            if vertices[..index].iter().any(|v| v.name == vertex.name)
                || !(plan.scene_index() + 1..plan.compiled().pass_count()).any(|i| {
                    plan.pass_name(i) == Some(vertex.name)
                        && plan.descriptor(i).is_some_and(|p| p.geometry().is_some())
                })
            {
                return Err(BackendError(format!(
                    "Invalid or duplicate geometry stage {}",
                    vertex.name
                )));
            }
        }
        let fragments = plan
            .passes()
            .enumerate()
            .skip(plan.scene_index() + 1)
            .filter(|(_, kind)| kind.is_graphics())
            .map(|(i, _)| {
                let name = plan.pass_name(i).unwrap();
                graphics
                    .iter()
                    .find(|stage| stage.name == name)
                    .map(|s| {
                        (
                            s.fragment,
                            vertices.iter().find(|v| v.name == name).map(|v| v.shader),
                        )
                    })
                    .ok_or_else(|| BackendError(format!("Missing fragment shader for {name}")))
            })
            .collect::<BackendResult<Vec<_>>>()?;
        self.prepare_program(desc, plan, &fragments, &compute, false)
    }

    fn prepare_compute_chain(
        &mut self,
        desc: &FrameProgram<'_>,
        additional: &[super::ComputeStage<'_>],
        composite: Option<&str>,
    ) -> BackendResult<()> {
        let graph = desc.compute_graph(additional, composite.is_some())?;
        self.prepare_program(
            desc,
            FramePlan::from_graph(desc, graph)?,
            composite.map(|s| (s, None)).as_slice(),
            additional,
            false,
        )
    }
    fn extent(&self) -> [u32; 2] {
        let (w, h) = self.window.get_framebuffer_size();
        [w.max(0) as u32, h.max(0) as u32]
    }
    fn prepare_hdr(
        &mut self,
        desc: &FrameProgram<'_>,
        graph: crate::RenderGraph,
        composite: &str,
    ) -> BackendResult<()> {
        self.prepare_program(
            desc,
            FramePlan::from_graph(desc, graph)?,
            &[(composite, None)],
            &[],
            false,
        )
    }
    fn query_instance(&mut self, instance: u32) -> BackendResult<()> {
        let program = self.active()?;
        if !matches!(program.draw, super::Draw::Direct {instances, ..} if instance < instances) {
            return Err(BackendError(
                "Occlusion query requires a valid direct instance".into(),
            ));
        }
        let program = self.program.as_mut().unwrap();
        if program.probe.is_some() {
            return Err(BackendError(
                "A query is already scheduled for this draw".into(),
            ));
        }
        if program.query.is_none() {
            program.query = Some(occlusion::Query::new(self.device.clone())?);
        }
        program.probe = Some(instance);
        Ok(())
    }

    fn poll_occlusion(&mut self) -> BackendResult<Option<super::OcclusionResult>> {
        self.active()?;
        let Some(query) = self.program.as_mut().unwrap().query.as_mut() else {
            return Ok(None);
        };
        if query.pending() && unsafe { self.device.raw.get_fence_status(self.commands.done) }? {
            query.resolve()?;
        }
        Ok(query.take())
    }

    fn set_draw(&mut self, draw: super::Draw) -> BackendResult<()> {
        draw.validate(self.active()?.resources.storage.size)?;
        let program = self.program.as_mut().unwrap();
        program.probe = None;
        program.draw = draw;
        program.first_vertex = 0;
        program.first_instance = 0;
        Ok(())
    }
    fn set_debug_draw(
        &mut self,
        draw: &crate::DebugDraw,
        view_projection: crate::Matrix4,
    ) -> BackendResult<()> {
        self.prepare_debug(draw, view_projection)
    }
    fn submit_image(&mut self) -> BackendResult<Option<crate::SampledTexture>> {
        self.read_frame_image()
    }
    fn submit_sample(&mut self) -> BackendResult<Option<[u8; 4]>> {
        self.active()?;
        let [w, h] = self.extent();
        self.check_target_extent(w, h)?;
        let _scope = self.profiler.scope("backend.submit");
        if !self.chain.capture && !self.rebuild {
            return Err(BackendError(
                "Swapchain does not support UNORM pixel readback".into(),
            ));
        }
        self.prepare_performance_overlay()?;
        let Some(started) = self.begin_frame(true)? else {
            return Ok(None);
        };
        if !self.finish_frame(Readback::Pixel, started)? {
            return Ok(None);
        }
        self.wait_for_submission()?;
        let mut pixel = [0u8; 4];
        let storage = &self.active()?.resources.storage;
        storage.mapped(storage.size, |p| unsafe {
            std::ptr::copy_nonoverlapping(p.add(storage.size), pixel.as_mut_ptr(), 4)
        })?;
        if self.chain.format == vk::Format::B8G8R8A8_UNORM {
            pixel.swap(0, 2)
        }
        Ok(Some(pixel))
    }

    fn submit(&mut self) -> BackendResult<bool> {
        self.active()?;
        let [w, h] = self.extent();
        self.check_target_extent(w, h)?;
        let _scope = self.profiler.scope("backend.submit");
        self.prepare_performance_overlay()?;
        let Some(started) = self.begin_frame(false)? else {
            return Ok(false);
        };
        self.finish_frame(Readback::None, started)
    }
}
impl Drop for VulkanBackend {
    fn drop(&mut self) {
        if let Some(markers) = &self.device.markers {
            for _ in 0..self.debug_groups {
                unsafe { markers.queue_end_debug_utils_label(self.device.queue) }
            }
        }
        unsafe {
            let _ = self.device.raw.device_wait_idle();
        }
    }
}

impl VulkanBackend {
    fn prepare_program(
        &mut self,
        desc: &FrameProgram<'_>,
        plan: FramePlan,
        fragments: &[(&str, Option<&str>)],
        additional: &[super::ComputeStage<'_>],
        tessellated: bool,
    ) -> BackendResult<()> {
        if self.failure.is_some() {
            return Err(BackendError("Backend requires recreation".into()));
        }
        if plan.compute_passes() > plan.scene_index() && additional.is_empty() {
            return Err(BackendError(
                "Image compute requires a dedicated shader".into(),
            ));
        }
        if !additional.is_empty()
            && plan.compute_passes() != additional.len() + usize::from(plan.scene_index() > 0)
        {
            return Err(BackendError("Compute stage count mismatch".into()));
        }
        for stage in additional {
            if stage
                .workgroups
                .into_iter()
                .zip(self.device.limits.max_compute_work_group_count)
                .any(|(n, max)| n == 0 || n > max)
            {
                return Err(BackendError(format!("Invalid dispatch for {}", stage.name)));
            }
        }
        if plan.graphics_passes() != fragments.len() + 1 {
            return Err(BackendError(
                "HDR graph and composite shader must be specified together".into(),
            ));
        }
        let target_bytes = graph_targets::GraphTargets::estimate(&plan, self.chain.size)?;
        if let Some(budget) = self.budget {
            let [w, h] = desc.image_size;
            let bytes = (desc.buffer_bytes as u64)
                .saturating_add(w as u64 * h as u64 * 4)
                .saturating_add(target_bytes);
            if !budget.can_allocate(self.device().resource_statistics(), bytes) {
                return Err(BackendError("Frame resource budget exceeded".into()));
            }
        }
        let post = fragments
            .iter()
            .zip(
                plan.passes()
                    .skip(plan.scene_index() + 1)
                    .zip(plan.intermediate_inputs())
                    .filter_map(|(kind, inputs)| kind.is_graphics().then_some(inputs)),
            )
            .map(|(&(shader, vertex), indices)| (shader, vertex, indices[0] != indices[1]))
            .collect::<Vec<_>>();
        let resources = Resources::new(self.device.clone(), desc, plan.targets().len())?;
        let targets = resources.create_targets(self.chain.size, &plan)?;
        let pipeline_entry = self.cache.resolve(
            self.device.clone(),
            resources.layout,
            graph_targets::GraphFormats {
                tessellated,
                ..graph_targets::GraphFormats::new(&plan, self.chain.format)?
            },
            [desc.compute, desc.vertex, desc.fragment],
            &post,
            &additional
                .iter()
                .map(|stage| stage.shader)
                .collect::<Vec<_>>(),
        )?;

        self.wait_for_submission()?;
        self.commands
            .reserve_timestamps(plan.compiled().pass_count())?;
        let timings = if self.device.timestamp_bits > 0 {
            metrics::timings(&plan)
        } else {
            Vec::new()
        };

        self.generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| BackendError("Resource generation overflow".into()))?;
        let primary = plan
            .descriptor(plan.scene_index())
            .unwrap()
            .geometry()
            .unwrap_or(crate::GeometryDraw::new(3, 1));
        let pass_labels = markers::pass_labels(&plan, self.supports_debug_markers());
        self.install_program(Program {
            pass_labels,
            retained: None,
            generation: self.generation,
            pipeline_entry,
            debug: None,
            targets,
            resources,
            plan,
            timings,
            extra_groups: additional.iter().map(|s| s.workgroups).collect(),
            first_vertex: primary.first_vertex,
            first_instance: primary.first_instance,
            query: None,
            probe: None,
            draw: super::Draw::Direct {
                vertices: primary.vertices,
                instances: primary.instances,
            },
        });
        Ok(())
    }
}
