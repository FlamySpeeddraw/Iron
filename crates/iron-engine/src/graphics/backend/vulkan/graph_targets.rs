use super::{BackendError, BackendResult, Device, FramePlan, attachment::Attachment};
use crate::{TextureFormat, backend::FrameTarget};
use ash::vk;
use std::rc::Rc;

#[derive(PartialEq, Clone)]
pub(super) struct GraphFormats {
    pub tessellated: bool,
    pub graphics: Vec<vk::Format>,
    pub alpha: bool,
    pub initial_compute: usize,
    pub geometry: Vec<bool>,
}
impl GraphFormats {
    pub fn new(plan: &FramePlan, display: vk::Format) -> BackendResult<Self> {
        let mut graphics = plan
            .targets()
            .iter()
            .filter(|t| t.writer.is_graphics())
            .map(|t| format(t.format))
            .collect::<BackendResult<Vec<_>>>()?;
        graphics.push(display);
        Ok(Self {
            graphics,
            tessellated: false,
            alpha: plan.alpha_indirect().is_some(),
            initial_compute: plan.scene_index(),
            geometry: plan
                .passes()
                .enumerate()
                .skip(plan.scene_index() + 1)
                .filter(|(_, kind)| kind.is_graphics())
                .map(|(i, _)| plan.descriptor(i).unwrap().geometry().is_some())
                .collect(),
        })
    }
}
fn format(value: TextureFormat) -> BackendResult<vk::Format> {
    use TextureFormat::*;
    Ok(match value {
        R8 => vk::Format::R8_UNORM,
        Rg8 => vk::Format::R8G8_UNORM,
        Rgb8 => vk::Format::R8G8B8_UNORM,
        Rgba8 => vk::Format::R8G8B8A8_UNORM,
        Srgb8 => vk::Format::R8G8B8_SRGB,
        Srgb8Alpha8 => vk::Format::R8G8B8A8_SRGB,
        R16F => vk::Format::R16_SFLOAT,
        Rg16F => vk::Format::R16G16_SFLOAT,
        Rgb16F => vk::Format::R16G16B16_SFLOAT,
        Rgba16F => vk::Format::R16G16B16A16_SFLOAT,
        R32F => vk::Format::R32_SFLOAT,
        Rg32F => vk::Format::R32G32_SFLOAT,
        Rgb32F => vk::Format::R32G32B32_SFLOAT,
        Rgba32F => vk::Format::R32G32B32A32_SFLOAT,
        _ => return Err(BackendError("Expected a color target".into())),
    })
}
fn allocate(
    device: Rc<Device>,
    target: &FrameTarget,
    screen: vk::Extent2D,
    history: bool,
    alpha: bool,
) -> BackendResult<Attachment> {
    let (size, format, usage) =
        image_spec(&device, target, screen, history, alpha)?.ok_or_else(|| {
            BackendError(format!(
                "Unsupported graph image {:?} for {:?} at {}x{} (history={history}, alpha={alpha})",
                target.format, target.writer, screen.width, screen.height
            ))
        })?;
    Attachment::new(device, size, format, usage, vk::ImageAspectFlags::COLOR)
}

pub(super) struct GraphTargets {
    pub history: Option<(usize, Attachment)>,
    pub history_ready: bool,
    pub colors: Vec<Rc<Attachment>>,
    physical_count: usize,
    pub depth: Option<Attachment>,
    pub bytes: u64,
}
impl GraphTargets {
    pub fn count(&self) -> usize {
        self.physical_count
            + usize::from(self.history.is_some())
            + usize::from(self.depth.is_some())
    }

    fn depth_size(plan: &FramePlan, screen: vk::Extent2D) -> BackendResult<Option<vk::Extent2D>> {
        let (mut width, mut height) = (screen.width, screen.height);
        for (i, target) in plan.targets().iter().enumerate() {
            if i == 0
                || plan
                    .descriptor(plan.scene_index() + i)
                    .unwrap()
                    .geometry()
                    .is_some()
            {
                let (w, h) = target
                    .size
                    .resolve(screen.width, screen.height)
                    .ok_or_else(|| BackendError("Invalid scene dimensions".into()))?;
                width = width.max(w);
                height = height.max(h);
            }
        }
        Ok((width > screen.width || height > screen.height)
            .then_some(vk::Extent2D { width, height }))
    }

    pub fn estimate(plan: &FramePlan, screen: vk::Extent2D) -> BackendResult<u64> {
        let bytes = plan.target_bytes(screen.width, screen.height)?;
        if let Some(size) = Self::depth_size(plan, screen)? {
            let pixels = u64::from(size.width) * u64::from(size.height);
            return pixels
                .checked_mul(4)
                .and_then(|d| d.checked_add(bytes))
                .ok_or_else(|| BackendError("Graph depth allocation overflow".into()));
        }
        Ok(bytes)
    }
    pub fn new(device: Rc<Device>, plan: &FramePlan, screen: vk::Extent2D) -> BackendResult<Self> {
        let bytes = Self::estimate(plan, screen)?;
        let mut colors: Vec<Rc<Attachment>> = Vec::with_capacity(plan.targets().len());
        for (i, target) in plan.targets().iter().enumerate() {
            let slot = plan.target_slot(i).unwrap();
            let color = if slot == i {
                Rc::new(allocate(
                    device.clone(),
                    target,
                    screen,
                    false,
                    i == 0 && plan.alpha_indirect().is_some(),
                )?)
            } else {
                colors[slot].clone()
            };
            if slot == i && device.markers.is_some() {
                let pass = plan.pass_name(plan.scene_index() + i).unwrap_or("Pass");
                let name = std::ffi::CString::new(format!("Target {i} ({pass})"))
                    .unwrap_or_else(|_| c"Graph target".into());
                device.name(color.image, &name)?;
                device.name(color.view, &name)?;
            }
            colors.push(color);
        }
        let history = if let Some(i) = plan.history_target() {
            Some((
                i,
                allocate(device.clone(), &plan.targets()[i], screen, true, false)?,
            ))
        } else {
            None
        };
        let depth = Self::depth_size(plan, screen)?
            .map(|size| {
                Attachment::new(
                    device,
                    size,
                    vk::Format::D32_SFLOAT,
                    vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
                    vk::ImageAspectFlags::DEPTH,
                )
            })
            .transpose()?;
        Ok(Self {
            bytes,
            colors,
            history,
            history_ready: false,
            physical_count: plan.target_count(),
            depth,
        })
    }
}

fn image_spec(
    device: &Device,
    target: &FrameTarget,
    screen: vk::Extent2D,
    history: bool,
    alpha: bool,
) -> BackendResult<Option<(vk::Extent2D, vk::Format, vk::ImageUsageFlags)>> {
    use vk::{FormatFeatureFlags as F, ImageUsageFlags as U};
    let (width, height) = target
        .size
        .resolve(screen.width, screen.height)
        .ok_or_else(|| BackendError("Invalid graph image size".into()))?;
    let size = vk::Extent2D { width, height };
    let format = format(target.format)?;
    let mut features = F::SAMPLED_IMAGE;
    let mut usage = U::SAMPLED;
    if alpha {
        features |= F::COLOR_ATTACHMENT_BLEND;
    }
    if target.writer.is_graphics() {
        usage |= U::COLOR_ATTACHMENT;
        features |= F::COLOR_ATTACHMENT;
    } else {
        usage |= U::TRANSFER_DST;
        features |= F::TRANSFER_DST;
        if target.writer.is_compute() {
            usage |= U::STORAGE;
            features |= F::STORAGE_IMAGE;
        } else {
            features |= F::BLIT_DST;
        }
    }
    if history {
        usage = U::TRANSFER_DST | U::SAMPLED;
        features = F::TRANSFER_DST | F::SAMPLED_IMAGE;
    } else if target.transfer_source {
        usage |= U::TRANSFER_SRC;
        features |= F::BLIT_SRC | F::TRANSFER_SRC;
    }
    let instance = &device.surface.instance;
    let props = unsafe { instance.get_physical_device_format_properties(device.physical, format) };
    if !props.optimal_tiling_features.contains(features) {
        return Ok(None);
    }
    let limits = match unsafe {
        instance.get_physical_device_image_format_properties(
            device.physical,
            format,
            vk::ImageType::TYPE_2D,
            vk::ImageTiling::OPTIMAL,
            usage,
            vk::ImageCreateFlags::empty(),
        )
    } {
        Ok(limits) => limits,
        Err(vk::Result::ERROR_FORMAT_NOT_SUPPORTED) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if width > limits.max_extent.width
        || height > limits.max_extent.height
        || (target.writer.is_graphics()
            && (width > device.limits.max_framebuffer_width
                || height > device.limits.max_framebuffer_height
                || width > device.limits.max_viewport_dimensions[0]
                || height > device.limits.max_viewport_dimensions[1]))
    {
        return Ok(None);
    }
    Ok(Some((size, format, usage)))
}

pub(super) fn target_support(
    device: &Device,
    screen: vk::Extent2D,
) -> BackendResult<crate::SceneTargetSupport> {
    let hdr = FrameTarget {
        format: TextureFormat::Rgba16F,
        size: crate::RenderResourceSize::FullResolution,
        writer: crate::RenderPassKind::Graphics,
        transfer_source: false,
    };
    let geometry = FrameTarget {
        format: TextureFormat::Rgba32F,
        ..hdr
    };
    let temporal = FrameTarget {
        transfer_source: true,
        ..hdr
    };
    let supports = |target: &FrameTarget, history| {
        image_spec(device, target, screen, history, false).map(|spec| spec.is_some())
    };
    Ok(crate::SceneTargetSupport {
        hdr: supports(&hdr, false)?,
        geometry: supports(&geometry, false)?,
        history: supports(&temporal, false)? && supports(&temporal, true)?,
    })
}
