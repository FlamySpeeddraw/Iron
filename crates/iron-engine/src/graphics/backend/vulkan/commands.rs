use super::{
    BackendResult, Program,
    device::Device,
    swapchain::{Swapchain, color_range},
};
use crate::RenderPassKind;
use ash::vk;
use std::rc::Rc;
pub(super) struct Commands {
    device: Rc<Device>,
    pool: vk::CommandPool,
    pub buffer: vk::CommandBuffer,
    pub acquired: vk::Semaphore,
    pub done: vk::Fence,
    pub timestamps: vk::QueryPool,
    timestamp_capacity: u32,
}
pub(super) fn transition(
    image: vk::Image,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
    src: vk::AccessFlags,
    dst: vk::AccessFlags,
) -> vk::ImageMemoryBarrier<'static> {
    vk::ImageMemoryBarrier::default()
        .image(image)
        .subresource_range(color_range())
        .old_layout(old)
        .new_layout(new)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .src_access_mask(src)
        .dst_access_mask(dst)
}
impl Commands {
    pub fn new(device: Rc<Device>) -> BackendResult<Self> {
        let mut c = Self {
            device,
            pool: vk::CommandPool::null(),
            buffer: vk::CommandBuffer::null(),
            acquired: vk::Semaphore::null(),
            done: vk::Fence::null(),
            timestamps: vk::QueryPool::null(),
            timestamp_capacity: 0,
        };
        let d = &c.device.raw;
        unsafe {
            c.pool = d.create_command_pool(
                &vk::CommandPoolCreateInfo::default().queue_family_index(c.device.family),
                None,
            )?;
            c.buffer = d.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(c.pool)
                    .command_buffer_count(1)
                    .level(vk::CommandBufferLevel::PRIMARY),
            )?[0];
            c.acquired = d.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
            c.done = d.create_fence(
                &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                None,
            )?;
        }
        if c.device.markers.is_some() {
            c.device.name(c.buffer, c"Iron commands")?;
            c.device.name(c.done, c"Iron submission fence")?;
        }
        Ok(c)
    }
    pub fn reserve_timestamps(&mut self, passes: usize) -> BackendResult<()> {
        if self.device.timestamp_bits == 0 {
            return Ok(());
        }
        let count = u32::try_from(passes)
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| super::BackendError("Timestamp query count overflow".into()))?;
        if count > self.timestamp_capacity {
            unsafe {
                let d = &self.device.raw;
                let pool = d.create_query_pool(
                    &vk::QueryPoolCreateInfo::default()
                        .query_type(vk::QueryType::TIMESTAMP)
                        .query_count(count),
                    None,
                )?;
                d.destroy_query_pool(self.timestamps, None);
                self.timestamps = pool;
                self.timestamp_capacity = count;
            }
        }
        Ok(())
    }
    pub fn wait(&self) -> BackendResult<()> {
        Ok(unsafe {
            self.device
                .raw
                .wait_for_fences(&[self.done], true, u64::MAX)
        }?)
    }
    pub fn submit_texture(
        &self,
        texture: &super::texture::Texture,
        buffer: vk::Buffer,
        upload: bool,
    ) -> BackendResult<()> {
        use vk::{AccessFlags as A, ImageLayout as L, PipelineStageFlags as S};
        let d = &self.device.raw;
        let cmd = self.buffer;
        let (old, src) = if texture.initialized {
            (L::GENERAL, A::MEMORY_WRITE)
        } else {
            (L::UNDEFINED, A::empty())
        };
        let (layout, access) = if upload {
            (L::TRANSFER_DST_OPTIMAL, A::TRANSFER_WRITE)
        } else {
            (L::TRANSFER_SRC_OPTIMAL, A::TRANSFER_READ)
        };
        let range = color_range().level_count(texture.levels);
        let mut offset = 0;
        let region: Vec<_> = (0..texture.levels)
            .map(|level| {
                let size = texture.size.map(|x| (x >> level).max(1));
                let start = offset;
                offset += texture
                    .sampled
                    .unwrap_or(crate::SampledFormat::Rgba8)
                    .bytes(size);
                vk::BufferImageCopy::default()
                    .buffer_offset(start)
                    .image_subresource(
                        vk::ImageSubresourceLayers::default()
                            .mip_level(level)
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .layer_count(1),
                    )
                    .image_extent(vk::Extent3D {
                        width: size[0],
                        height: size[1],
                        depth: 1,
                    })
            })
            .collect();
        unsafe {
            d.reset_command_pool(self.pool, vk::CommandPoolResetFlags::empty())?;
            d.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            let transfer = self.device.region(
                cmd,
                if upload {
                    c"Upload texture"
                } else {
                    c"Read texture"
                },
                [1., 0.62, 0.12, 1.],
            );
            d.cmd_pipeline_barrier(
                cmd,
                S::ALL_COMMANDS,
                S::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[transition(texture.image, old, layout, src, access).subresource_range(range)],
            );
            if upload {
                d.cmd_copy_buffer_to_image(cmd, buffer, texture.image, layout, &region);
            } else {
                d.cmd_copy_image_to_buffer(cmd, texture.image, layout, buffer, &region);
            }
            d.cmd_pipeline_barrier(
                cmd,
                S::TRANSFER,
                S::ALL_COMMANDS | S::HOST,
                vk::DependencyFlags::empty(),
                &[vk::MemoryBarrier::default()
                    .src_access_mask(A::TRANSFER_WRITE)
                    .dst_access_mask(A::HOST_READ)],
                &[],
                &[transition(
                    texture.image,
                    layout,
                    L::GENERAL,
                    access,
                    A::MEMORY_READ | A::MEMORY_WRITE,
                )
                .subresource_range(range)],
            );
            drop(transfer);
            d.end_command_buffer(cmd)?;
            d.reset_fences(&[self.done])?;
            d.queue_submit(
                self.device.queue,
                &[vk::SubmitInfo::default().command_buffers(&[cmd])],
                self.done,
            )?;
        }
        Ok(())
    }
    pub fn upload(&self, target: vk::Buffer, bytes: &[u8]) -> BackendResult<()> {
        let d = &self.device.raw;
        unsafe {
            d.reset_command_pool(self.pool, vk::CommandPoolResetFlags::empty())?;
            d.begin_command_buffer(
                self.buffer,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            let transfer = self
                .device
                .region(self.buffer, c"Upload storage", [1., 0.62, 0.12, 1.]);
            for (index, chunk) in bytes.chunks(65536).enumerate() {
                d.cmd_update_buffer(self.buffer, target, index as u64 * 65536, chunk);
            }
            let barrier = vk::MemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE);
            d.cmd_pipeline_barrier(
                self.buffer,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::ALL_COMMANDS | vk::PipelineStageFlags::HOST,
                vk::DependencyFlags::empty(),
                &[barrier],
                &[],
                &[],
            );
            drop(transfer);
            d.end_command_buffer(self.buffer)?;
            d.reset_fences(&[self.done])?;
            d.queue_submit(
                self.device.queue,
                &[vk::SubmitInfo::default().command_buffers(&[self.buffer])],
                self.done,
            )?;
        }
        Ok(())
    }
    pub fn record(
        &self,
        program: &Program,
        chain: &Swapchain,
        index: usize,
        capture: bool,
        clear_color: [f32; 4],
    ) -> BackendResult<()> {
        use vk::{
            AccessFlags as A, ImageLayout as L, PipelineBindPoint as B, PipelineStageFlags as S,
        };
        let d = &self.device.raw;
        let cmd = self.buffer;
        let image = chain.images[index];
        let pipes = &program.pipeline_entry.pipelines;
        let resources = &program.resources;
        unsafe {
            d.reset_command_pool(self.pool, vk::CommandPoolResetFlags::empty())?;
            d.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            let frame = self
                .device
                .region(cmd, c"Iron frame", [0.18, 0.35, 0.8, 1.]);
            if program.probe.is_some() {
                d.cmd_reset_query_pool(cmd, program.query.as_ref().unwrap().pool, 0, 1);
            }
            if self.device.timestamp_bits > 0 {
                d.cmd_reset_query_pool(
                    cmd,
                    self.timestamps,
                    0,
                    program.plan.compiled().pass_count() as u32
                        + 1
                        + u32::from(program.has_debug_draw()),
                );
                d.cmd_write_timestamp(cmd, S::TOP_OF_PIPE, self.timestamps, 0);
            }
            let targets = super::target_commands::TargetCommands {
                device: d,
                command: cmd,
            };
            let texture = &resources.texture;
            if !texture.initialized {
                d.cmd_pipeline_barrier(
                    cmd,
                    S::TOP_OF_PIPE,
                    S::TRANSFER,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[],
                    &[transition(
                        texture.image,
                        L::UNDEFINED,
                        L::GENERAL,
                        A::empty(),
                        A::TRANSFER_WRITE,
                    )],
                );
                d.cmd_clear_color_image(
                    cmd,
                    texture.image,
                    L::GENERAL,
                    &vk::ClearColorValue { float32: [0.; 4] },
                    &[color_range()],
                );
            }

            let scene = program.plan.scene_index();
            let mut compute = 0;
            let mut graphics = 0;
            for (i, pass) in program.plan.passes().enumerate() {
                let _pass_region = program
                    .pass_labels
                    .get(i)
                    .and_then(|label| self.device.region(cmd, &label.text, label.color()));
                let target = i
                    .checked_sub(scene)
                    .and_then(|j| program.targets.colors.get(j));
                let history = program
                    .targets
                    .history
                    .as_ref()
                    .filter(|(index, _)| i == scene + index);
                if let Some((_, image)) = history
                    && !program.targets.history_ready
                {
                    targets.update_history(image, None);
                }
                if let Some(output) = target {
                    targets.begin(
                        output,
                        pass,
                        program.plan.target_slot(i - scene) != Some(i - scene),
                    );
                }
                let area = vk::Rect2D::default().extent(target.map_or(chain.size, |a| a.size));

                match pass {
                    RenderPassKind::Compute => {
                        if i == 0 {
                            d.cmd_pipeline_barrier(
                                cmd,
                                S::ALL_COMMANDS,
                                S::COMPUTE_SHADER,
                                vk::DependencyFlags::empty(),
                                &[vk::MemoryBarrier::default()
                                    .src_access_mask(A::MEMORY_WRITE)
                                    .dst_access_mask(A::SHADER_READ | A::SHADER_WRITE)],
                                &[],
                                &[],
                            );
                        } else if i < scene {
                            let barrier = vk::MemoryBarrier::default()
                                .src_access_mask(A::SHADER_WRITE)
                                .dst_access_mask(A::SHADER_READ | A::SHADER_WRITE);
                            d.cmd_pipeline_barrier(
                                cmd,
                                S::COMPUTE_SHADER,
                                S::COMPUTE_SHADER,
                                vk::DependencyFlags::empty(),
                                &[barrier],
                                &[],
                                &[],
                            );
                        }
                        d.cmd_bind_pipeline(
                            cmd,
                            B::COMPUTE,
                            if pipes.compute.len() == 1 {
                                pipes.compute[0]
                            } else {
                                pipes.compute[compute]
                            },
                        );
                        d.cmd_bind_descriptor_sets(
                            cmd,
                            B::COMPUTE,
                            pipes.layout,
                            0,
                            &[if i < scene {
                                resources.set
                            } else {
                                resources.composite[i - scene - 1]
                            }],
                            &[],
                        );
                        let [x, y, z] = program.dispatch(compute);
                        compute += 1;
                        d.cmd_dispatch(cmd, x, y, z);
                    }
                    RenderPassKind::Graphics => {
                        let draw = program.plan.descriptor(i).unwrap().geometry();
                        if i == scene {
                            let visible = vk::MemoryBarrier::default()
                                .src_access_mask(A::MEMORY_WRITE)
                                .dst_access_mask(
                                    A::SHADER_READ
                                        | A::HOST_READ
                                        | A::INDIRECT_COMMAND_READ
                                        | A::INDEX_READ,
                                );
                            d.cmd_pipeline_barrier(
                                cmd,
                                S::ALL_COMMANDS,
                                S::ALL_GRAPHICS | S::HOST | S::DRAW_INDIRECT,
                                vk::DependencyFlags::empty(),
                                &[visible],
                                &[],
                                &[],
                            );
                            d.cmd_pipeline_barrier(
                                cmd,
                                S::COLOR_ATTACHMENT_OUTPUT,
                                S::COLOR_ATTACHMENT_OUTPUT,
                                vk::DependencyFlags::empty(),
                                &[],
                                &[],
                                &[transition(
                                    image,
                                    L::UNDEFINED,
                                    L::COLOR_ATTACHMENT_OPTIMAL,
                                    A::empty(),
                                    A::COLOR_ATTACHMENT_WRITE,
                                )],
                            );
                        }
                        let color = vk::RenderingAttachmentInfo::default()
                            .image_view(target.map_or(chain.views[index], |a| a.view))
                            .image_layout(L::COLOR_ATTACHMENT_OPTIMAL)
                            .load_op(vk::AttachmentLoadOp::CLEAR)
                            .store_op(vk::AttachmentStoreOp::STORE)
                            .clear_value(vk::ClearValue {
                                color: vk::ClearColorValue {
                                    float32: clear_color,
                                },
                            });
                        let depth = if i == scene || draw.is_some() {
                            let scene_depth =
                                program.targets.depth.as_ref().unwrap_or(&chain.depth);
                            let depth_layout = L::DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
                            let stages = S::EARLY_FRAGMENT_TESTS | S::LATE_FRAGMENT_TESTS;
                            let depth_barrier = transition(
                                scene_depth.image,
                                L::UNDEFINED,
                                depth_layout,
                                A::empty(),
                                A::DEPTH_STENCIL_ATTACHMENT_READ
                                    | A::DEPTH_STENCIL_ATTACHMENT_WRITE,
                            )
                            .subresource_range(
                                super::swapchain::color_range()
                                    .aspect_mask(vk::ImageAspectFlags::DEPTH),
                            );
                            d.cmd_pipeline_barrier(
                                cmd,
                                stages,
                                stages,
                                vk::DependencyFlags::empty(),
                                &[],
                                &[],
                                &[depth_barrier],
                            );
                            let depth = vk::RenderingAttachmentInfo::default()
                                .image_view(scene_depth.view)
                                .image_layout(depth_layout)
                                .load_op(vk::AttachmentLoadOp::CLEAR)
                                .store_op(vk::AttachmentStoreOp::DONT_CARE)
                                .clear_value(vk::ClearValue {
                                    depth_stencil: vk::ClearDepthStencilValue {
                                        depth: 1.0,
                                        stencil: 0,
                                    },
                                });
                            Some(depth)
                        } else {
                            None
                        };
                        let colors = [color];
                        let mut rendering = vk::RenderingInfo::default()
                            .render_area(area)
                            .layer_count(1)
                            .color_attachments(&colors);
                        if let Some(depth) = depth.as_ref() {
                            rendering = rendering.depth_attachment(depth);
                        }
                        d.cmd_begin_rendering(cmd, &rendering);
                        let (pipeline, set) = if i == scene {
                            (pipes.graphics, resources.set)
                        } else {
                            let p = pipes.composite[graphics];
                            graphics += 1;
                            (p, resources.composite[i - scene - 1])
                        };
                        d.cmd_bind_pipeline(cmd, B::GRAPHICS, pipeline);
                        d.cmd_bind_descriptor_sets(cmd, B::GRAPHICS, pipes.layout, 0, &[set], &[]);
                        targets.viewport(area);
                        if i != scene {
                            let draw = draw.unwrap_or(crate::GeometryDraw::new(3, 1));
                            d.cmd_draw(
                                cmd,
                                draw.vertices,
                                draw.instances,
                                draw.first_vertex,
                                draw.first_instance,
                            );
                        } else {
                            match program.draw {
                                crate::backend::Draw::Direct {
                                    vertices,
                                    instances,
                                } => {
                                    let draw = |first, count| {
                                        d.cmd_draw(
                                            cmd,
                                            vertices,
                                            count,
                                            program.first_vertex,
                                            program.first_instance + first,
                                        )
                                    };
                                    if let Some(index) = program.probe {
                                        let pool = program.query.as_ref().unwrap().pool;
                                        if index > 0 {
                                            draw(0, index);
                                        }
                                        d.cmd_begin_query(
                                            cmd,
                                            pool,
                                            0,
                                            vk::QueryControlFlags::empty(),
                                        );
                                        draw(index, 1);
                                        d.cmd_end_query(cmd, pool, 0);
                                        if index + 1 < instances {
                                            draw(index + 1, instances - index - 1);
                                        }
                                    } else {
                                        draw(0, instances);
                                    }
                                }
                                crate::backend::Draw::IndexedIndirect {
                                    offset,
                                    index_offset,
                                    format,
                                } => {
                                    let ty = match format {
                                        crate::backend::IndexFormat::U16 => vk::IndexType::UINT16,
                                        crate::backend::IndexFormat::U32 => vk::IndexType::UINT32,
                                    };
                                    d.cmd_bind_index_buffer(
                                        cmd,
                                        resources.storage.buffer,
                                        index_offset as u64,
                                        ty,
                                    );
                                    d.cmd_draw_indexed_indirect(
                                        cmd,
                                        resources.storage.buffer,
                                        offset as u64,
                                        1,
                                        20,
                                    );
                                }
                                crate::backend::Draw::Indirect { offset } => d.cmd_draw_indirect(
                                    cmd,
                                    resources.storage.buffer,
                                    offset as u64,
                                    1,
                                    16,
                                ),
                            }
                        }
                        if i == scene
                            && let Some(offset) = program.plan.alpha_indirect()
                        {
                            d.cmd_draw_indirect(
                                cmd,
                                resources.storage.buffer,
                                offset as u64,
                                1,
                                16,
                            );
                        }
                        d.cmd_end_rendering(cmd);
                    }
                    RenderPassKind::Transfer => {
                        let source = program.plan.intermediate_inputs()[i - scene - 1][0];
                        targets.blit(
                            &program.targets.colors[source],
                            &program.targets.colors[i - scene],
                            program.plan.descriptor(i).unwrap().transfer_regions(),
                        );
                    }
                    _ => unreachable!(),
                }
                if let Some(output) = target {
                    targets.finish(output, pass);
                    if let Some((_, image)) = history {
                        targets.update_history(image, Some(output));
                    }
                }
                if self.device.timestamp_bits > 0 {
                    d.cmd_write_timestamp(cmd, S::BOTTOM_OF_PIPE, self.timestamps, i as u32 + 1);
                }
            }
            if let Some(debug) = &program.debug
                && debug.vertices > 0
            {
                let _overlay = self
                    .device
                    .region(cmd, c"Debug drawing", [1., 0.2, 0.75, 1.]);
                debug.record(&targets, chain, index);
                if self.device.timestamp_bits > 0 {
                    d.cmd_write_timestamp(
                        cmd,
                        S::BOTTOM_OF_PIPE,
                        self.timestamps,
                        program.plan.compiled().pass_count() as u32 + 1,
                    );
                }
            }
            let (stage, layout, access) = if capture {
                self.device.command_marker(cmd, c"Read frame pixel");
                d.cmd_pipeline_barrier(
                    cmd,
                    S::COLOR_ATTACHMENT_OUTPUT,
                    S::TRANSFER,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[],
                    &[transition(
                        image,
                        L::COLOR_ATTACHMENT_OPTIMAL,
                        L::TRANSFER_SRC_OPTIMAL,
                        A::COLOR_ATTACHMENT_WRITE,
                        A::TRANSFER_READ,
                    )],
                );
                let layers = vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .layer_count(1);
                let region = vk::BufferImageCopy::default()
                    .buffer_offset(resources.storage.size as u64)
                    .image_subresource(layers)
                    .image_offset(vk::Offset3D {
                        x: (chain.size.width / 2) as i32,
                        y: (chain.size.height / 2) as i32,
                        z: 0,
                    })
                    .image_extent(vk::Extent3D {
                        width: 1,
                        height: 1,
                        depth: 1,
                    });
                d.cmd_copy_image_to_buffer(
                    cmd,
                    image,
                    L::TRANSFER_SRC_OPTIMAL,
                    resources.storage.buffer,
                    &[region],
                );
                let read = vk::MemoryBarrier::default()
                    .src_access_mask(A::TRANSFER_WRITE)
                    .dst_access_mask(A::HOST_READ);
                d.cmd_pipeline_barrier(
                    cmd,
                    S::TRANSFER,
                    S::HOST,
                    vk::DependencyFlags::empty(),
                    &[read],
                    &[],
                    &[],
                );
                (S::TRANSFER, L::TRANSFER_SRC_OPTIMAL, A::TRANSFER_READ)
            } else {
                (
                    S::COLOR_ATTACHMENT_OUTPUT,
                    L::COLOR_ATTACHMENT_OPTIMAL,
                    A::COLOR_ATTACHMENT_WRITE,
                )
            };
            d.cmd_pipeline_barrier(
                cmd,
                stage,
                S::BOTTOM_OF_PIPE,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[transition(
                    image,
                    layout,
                    L::PRESENT_SRC_KHR,
                    access,
                    A::empty(),
                )],
            );
            self.device.command_marker(cmd, c"Present");
            drop(frame);
            d.end_command_buffer(cmd)?;
        }
        Ok(())
    }
}
impl Drop for Commands {
    fn drop(&mut self) {
        unsafe {
            let d = &self.device.raw;
            d.destroy_command_pool(self.pool, None);
            d.destroy_query_pool(self.timestamps, None);
            d.destroy_semaphore(self.acquired, None);
            d.destroy_fence(self.done, None);
        }
    }
}
