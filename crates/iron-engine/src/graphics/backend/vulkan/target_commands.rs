use super::{attachment::Attachment, commands::transition, swapchain::color_range};
use crate::RenderPassKind;
use ash::vk::{self, AccessFlags as A, ImageLayout as L, PipelineStageFlags as S};

pub(super) struct TargetCommands<'a> {
    pub device: &'a ash::Device,
    pub command: vk::CommandBuffer,
}
impl TargetCommands<'_> {
    fn barrier(&self, src: S, dst: S, barrier: vk::ImageMemoryBarrier<'_>) {
        unsafe {
            self.device.cmd_pipeline_barrier(
                self.command,
                src,
                dst,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
        }
    }
    pub fn begin(&self, target: &Attachment, kind: RenderPassKind, reused: bool) {
        let image = target.image;
        let src = if reused {
            S::ALL_COMMANDS
        } else {
            S::TOP_OF_PIPE
        };
        let access = if reused {
            A::MEMORY_READ | A::MEMORY_WRITE
        } else {
            A::empty()
        };
        if kind.is_graphics() {
            self.barrier(
                src,
                S::COLOR_ATTACHMENT_OUTPUT,
                transition(
                    image,
                    L::UNDEFINED,
                    L::COLOR_ATTACHMENT_OPTIMAL,
                    access,
                    A::COLOR_ATTACHMENT_WRITE,
                ),
            );
        } else {
            self.barrier(
                src,
                S::TRANSFER,
                transition(
                    image,
                    L::UNDEFINED,
                    L::TRANSFER_DST_OPTIMAL,
                    access,
                    A::TRANSFER_WRITE,
                ),
            );
            if kind.is_compute() {
                unsafe {
                    self.device.cmd_clear_color_image(
                        self.command,
                        image,
                        L::TRANSFER_DST_OPTIMAL,
                        &vk::ClearColorValue { float32: [0.; 4] },
                        &[color_range()],
                    );
                }
                self.barrier(
                    S::TRANSFER,
                    S::COMPUTE_SHADER,
                    transition(
                        image,
                        L::TRANSFER_DST_OPTIMAL,
                        L::GENERAL,
                        A::TRANSFER_WRITE,
                        A::SHADER_WRITE,
                    ),
                );
            }
        }
    }
    pub fn finish(&self, target: &Attachment, kind: RenderPassKind) {
        let (stage, layout, access) = match kind {
            RenderPassKind::Graphics => (
                S::COLOR_ATTACHMENT_OUTPUT,
                L::COLOR_ATTACHMENT_OPTIMAL,
                A::COLOR_ATTACHMENT_WRITE,
            ),
            RenderPassKind::Compute => (
                S::COMPUTE_SHADER | S::TRANSFER,
                L::GENERAL,
                A::SHADER_WRITE | A::TRANSFER_WRITE,
            ),
            RenderPassKind::Transfer => (S::TRANSFER, L::TRANSFER_DST_OPTIMAL, A::TRANSFER_WRITE),
            RenderPassKind::Present => unreachable!(),
        };
        self.barrier(
            stage,
            S::FRAGMENT_SHADER | S::COMPUTE_SHADER | S::TRANSFER,
            transition(
                target.image,
                layout,
                L::GENERAL,
                access,
                A::SHADER_READ | A::TRANSFER_READ,
            ),
        );
    }
    pub fn update_history(&self, history: &Attachment, source: Option<&Attachment>) {
        self.barrier(
            S::ALL_COMMANDS,
            S::TRANSFER,
            transition(
                history.image,
                L::UNDEFINED,
                L::TRANSFER_DST_OPTIMAL,
                A::MEMORY_READ | A::MEMORY_WRITE,
                A::TRANSFER_WRITE,
            ),
        );
        unsafe {
            if let Some(src) = source {
                let layers = vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .layer_count(1);
                let region = vk::ImageCopy::default()
                    .src_subresource(layers)
                    .dst_subresource(layers)
                    .extent(vk::Extent3D {
                        width: history.size.width,
                        height: history.size.height,
                        depth: 1,
                    });
                self.device.cmd_copy_image(
                    self.command,
                    src.image,
                    L::GENERAL,
                    history.image,
                    L::TRANSFER_DST_OPTIMAL,
                    &[region],
                );
            } else {
                self.device.cmd_clear_color_image(
                    self.command,
                    history.image,
                    L::TRANSFER_DST_OPTIMAL,
                    &vk::ClearColorValue { float32: [0.; 4] },
                    &[color_range()],
                );
            }
        }
        self.barrier(
            S::TRANSFER,
            S::FRAGMENT_SHADER,
            transition(
                history.image,
                L::TRANSFER_DST_OPTIMAL,
                L::GENERAL,
                A::TRANSFER_WRITE,
                A::SHADER_READ,
            ),
        );
    }
    pub fn viewport(&self, area: vk::Rect2D) {
        unsafe {
            self.device.cmd_set_viewport(
                self.command,
                0,
                &[vk::Viewport::default()
                    .width(area.extent.width as f32)
                    .height(area.extent.height as f32)
                    .max_depth(1.)],
            );
            self.device.cmd_set_scissor(self.command, 0, &[area]);
        }
    }
    pub fn blit(
        &self,
        src: &Attachment,
        dst: &Attachment,
        regions: Option<[crate::ImageRegion; 2]>,
    ) {
        let offsets = |a: &Attachment, i: usize| {
            let r = regions.map_or(
                crate::ImageRegion::new(0, 0, a.size.width, a.size.height),
                |rects| rects[i],
            );
            let [x, y] = r.origin;
            let [w, h] = r.extent;
            [
                vk::Offset3D {
                    x: x as i32,
                    y: y as i32,
                    z: 0,
                },
                vk::Offset3D {
                    x: (x + w) as i32,
                    y: (y + h) as i32,
                    z: 1,
                },
            ]
        };
        if let Some([_, dest]) = regions
            && dest.extent != [dst.size.width, dst.size.height]
        {
            unsafe {
                self.device.cmd_clear_color_image(
                    self.command,
                    dst.image,
                    L::TRANSFER_DST_OPTIMAL,
                    &vk::ClearColorValue { float32: [0.; 4] },
                    &[color_range()],
                );
            }
            self.barrier(
                S::TRANSFER,
                S::TRANSFER,
                transition(
                    dst.image,
                    L::TRANSFER_DST_OPTIMAL,
                    L::TRANSFER_DST_OPTIMAL,
                    A::TRANSFER_WRITE,
                    A::TRANSFER_WRITE,
                ),
            );
        }
        let layer = vk::ImageSubresourceLayers::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .layer_count(1);
        let region = vk::ImageBlit::default()
            .src_subresource(layer)
            .dst_subresource(layer)
            .src_offsets(offsets(src, 0))
            .dst_offsets(offsets(dst, 1));
        unsafe {
            self.device.cmd_blit_image(
                self.command,
                src.image,
                L::GENERAL,
                dst.image,
                L::TRANSFER_DST_OPTIMAL,
                &[region],
                vk::Filter::NEAREST,
            );
        }
    }
}
