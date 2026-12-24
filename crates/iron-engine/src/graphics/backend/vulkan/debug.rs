use super::{
    BackendError, BackendResult, Pipelines, VulkanBackend, resources::Storage,
    swapchain::Swapchain, target_commands::TargetCommands,
};
use crate::{DebugDraw, Matrix4, Vector4};
use ash::vk;

pub(super) const VERTEX_BYTES: usize = 7 * size_of::<f32>();

pub(super) struct Overlay {
    buffer: Storage,
    pub(super) pipeline: Pipelines,
    pub vertices: u32,
}

impl VulkanBackend {
    pub(super) fn prepare_performance_overlay(&mut self) -> BackendResult<()> {
        if self.overlay.enabled && !self.active()?.has_debug_draw() {
            self.prepare_debug(&DebugDraw::default(), Matrix4::IDENTITY)?;
        }
        Ok(())
    }
    pub(super) fn prepare_debug(&mut self, draw: &DebugDraw, matrix: Matrix4) -> BackendResult<()> {
        self.active()?;
        if self.overlay.enabled || !draw.lines().is_empty() {
            self.wait_for_submission()?;
        }
        if self.overlay.enabled {
            let extent = self.window.get_framebuffer_size();
            self.overlay.draw(
                [extent.0.max(0) as u32, extent.1.max(0) as u32],
                self.frame_interval,
                self.metrics.latest,
                &self.metrics.history,
            );
        }
        let count = draw.lines().len() + self.overlay.lines().len();
        if count == 0 {
            if let Some(debug) = self.program.as_mut().unwrap().debug.as_mut() {
                debug.vertices = 0
            }
            return Ok(());
        }
        let size = count
            .checked_mul(2 * VERTEX_BYTES)
            .filter(|&n| {
                n <= isize::MAX as usize
                    && n <= self.device.limits.max_storage_buffer_range as usize
            })
            .ok_or_else(|| BackendError("Debug vertex buffer exceeds device limit".into()))?;
        if !matrix.is_finite() {
            return Err(BackendError("Invalid debug projection".into()));
        }
        self.commands
            .reserve_timestamps(self.active()?.plan.compiled().pass_count() + 1)?;
        let grow = self
            .active()?
            .debug
            .as_ref()
            .is_none_or(|d| d.buffer.size < size);
        if grow {
            if let Some(budget) = self.budget
                && !budget.can_allocate(self.device().resource_statistics(), size as u64)
            {
                return Err(BackendError("Debug vertex budget exceeded".into()));
            }
            let buffer = Storage::with_usage(
                self.device.clone(),
                size,
                vk::BufferUsageFlags::VERTEX_BUFFER,
            )?;
            let slot = &mut self.program.as_mut().unwrap().debug;
            if let Some(debug) = slot {
                debug.buffer = buffer
            } else {
                let pipeline = Pipelines::lines(self.device.clone(), self.chain.format)?;
                *slot = Some(Overlay {
                    buffer,
                    pipeline,
                    vertices: 0,
                });
            }
        }
        let debug = self.program.as_mut().unwrap().debug.as_mut().unwrap();
        debug.vertices = 0;
        let mut valid = true;
        debug.buffer.mapped(size, |ptr| {
            let bytes = unsafe { std::slice::from_raw_parts_mut(ptr, size) };
            let mut chunks = bytes.as_chunks_mut::<VERTEX_BYTES>().0.iter_mut();
            for (i, line) in draw.lines().iter().chain(self.overlay.lines()).enumerate() {
                for point in [line.start, line.end] {
                    let point = Vector4::from_vector3(point, 1.);
                    let clip = if i < draw.lines().len() {
                        matrix * point
                    } else {
                        point
                    };
                    if !clip.is_finite() || !line.color.is_finite() {
                        valid = false;
                        return;
                    }
                    let data = chunks.next().unwrap();
                    data[..16]
                        .copy_from_slice(clip.to_array().map(f32::to_ne_bytes).as_flattened());
                    data[16..].copy_from_slice(
                        line.color.to_array().map(f32::to_ne_bytes).as_flattened(),
                    );
                }
            }
        })?;
        if !valid {
            return Err(BackendError("Non-finite debug vertex".into()));
        }
        debug.vertices = (size / VERTEX_BYTES) as u32;
        Ok(())
    }
}

impl Overlay {
    pub fn bytes(&self) -> u64 {
        self.buffer.size as u64
    }
    pub fn record(&self, targets: &TargetCommands<'_>, chain: &Swapchain, index: usize) {
        let d = targets.device;
        let cmd = targets.command;
        let area = vk::Rect2D::default().extent(chain.size);
        let colors = [vk::RenderingAttachmentInfo::default()
            .image_view(chain.views[index])
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE)];
        let info = vk::RenderingInfo::default()
            .render_area(area)
            .layer_count(1)
            .color_attachments(&colors);
        unsafe {
            d.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::DependencyFlags::BY_REGION,
                &[vk::MemoryBarrier::default()
                    .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                    .dst_access_mask(
                        vk::AccessFlags::COLOR_ATTACHMENT_READ
                            | vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                    )],
                &[],
                &[],
            );
            d.cmd_begin_rendering(cmd, &info);
            targets.viewport(area);
            d.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline.graphics);
            d.cmd_bind_vertex_buffers(cmd, 0, &[self.buffer.buffer], &[0]);
            d.cmd_draw(cmd, self.vertices, 1, 0, 0);
            d.cmd_end_rendering(cmd);
        }
    }
}
