use super::{BackendError, BackendResult, device::Device};
use ash::vk;
use std::rc::Rc;

pub fn color_range() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1)
}
pub fn view(
    device: &ash::Device,
    image: vk::Image,
    format: vk::Format,
) -> BackendResult<vk::ImageView> {
    view_levels(device, image, format, 1)
}
pub fn view_levels(
    device: &ash::Device,
    image: vk::Image,
    format: vk::Format,
    levels: u32,
) -> BackendResult<vk::ImageView> {
    let info = vk::ImageViewCreateInfo::default()
        .image(image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(format)
        .subresource_range(color_range().level_count(levels));
    Ok(unsafe { device.create_image_view(&info, None) }?)
}
pub(super) struct Swapchain {
    device: Rc<Device>,
    pub handle: vk::SwapchainKHR,
    pub retired: bool,
    pub format: vk::Format,
    pub size: vk::Extent2D,
    pub capture: bool,
    pub depth: super::attachment::Attachment,
    pub images: Vec<vk::Image>,
    pub views: Vec<vk::ImageView>,
    pub rendered: Vec<vk::Semaphore>,
}
impl Swapchain {
    pub fn new(
        device: Rc<Device>,
        requested: vk::Extent2D,
        vsync: bool,
        old: Option<&mut Self>,
    ) -> Result<Self, super::recovery::SurfaceError> {
        let surface = &device.surface;
        unsafe {
            let caps = surface
                .loader
                .get_physical_device_surface_capabilities(device.physical, surface.handle)?;
            if !caps
                .supported_usage_flags
                .contains(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            {
                return Err(
                    BackendError("Surface does not support color attachments".into()).into(),
                );
            }
            let formats = surface
                .loader
                .get_physical_device_surface_formats(device.physical, surface.handle)?;
            let mut format = formats
                .iter()
                .find(|f| {
                    matches!(
                        f.format,
                        vk::Format::B8G8R8A8_UNORM | vk::Format::R8G8B8A8_UNORM
                    )
                })
                .or(formats.first())
                .copied()
                .ok_or_else(|| BackendError("No surface format".into()))?;
            if format.format == vk::Format::UNDEFINED {
                format.format = vk::Format::B8G8R8A8_UNORM;
            }
            let modes = surface
                .loader
                .get_physical_device_surface_present_modes(device.physical, surface.handle)?;
            let mode = if vsync {
                vk::PresentModeKHR::FIFO
            } else {
                [
                    vk::PresentModeKHR::MAILBOX,
                    vk::PresentModeKHR::IMMEDIATE,
                    vk::PresentModeKHR::FIFO,
                ]
                .into_iter()
                .find(|m| modes.contains(m))
                .unwrap_or(vk::PresentModeKHR::FIFO)
            };
            let size = if caps.current_extent.width != u32::MAX {
                caps.current_extent
            } else {
                vk::Extent2D {
                    width: requested
                        .width
                        .clamp(caps.min_image_extent.width, caps.max_image_extent.width),
                    height: requested
                        .height
                        .clamp(caps.min_image_extent.height, caps.max_image_extent.height),
                }
            };
            if size.width == 0 || size.height == 0 {
                return Err(super::recovery::SurfaceError::Retry);
            }
            let mut count = caps.min_image_count + 1;
            if caps.max_image_count > 0 {
                count = count.min(caps.max_image_count)
            }
            let alpha = [
                vk::CompositeAlphaFlagsKHR::OPAQUE,
                vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
                vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
                vk::CompositeAlphaFlagsKHR::INHERIT,
            ]
            .into_iter()
            .find(|f| caps.supported_composite_alpha.contains(*f))
            .ok_or_else(|| BackendError("No composite alpha mode".into()))?;
            let capture = caps
                .supported_usage_flags
                .contains(vk::ImageUsageFlags::TRANSFER_SRC)
                && matches!(
                    format.format,
                    vk::Format::R8G8B8A8_UNORM | vk::Format::B8G8R8A8_UNORM
                );
            let mut usage = vk::ImageUsageFlags::COLOR_ATTACHMENT;
            if capture {
                usage |= vk::ImageUsageFlags::TRANSFER_SRC
            }
            let previous = old.filter(|chain| !chain.retired);
            let old_handle = previous
                .as_ref()
                .map_or(vk::SwapchainKHR::null(), |chain| chain.handle);
            let info = vk::SwapchainCreateInfoKHR::default()
                .surface(surface.handle)
                .min_image_count(count)
                .image_format(format.format)
                .image_color_space(format.color_space)
                .image_extent(size)
                .image_array_layers(1)
                .image_usage(usage)
                .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
                .pre_transform(caps.current_transform)
                .composite_alpha(alpha)
                .present_mode(mode)
                .clipped(true)
                .old_swapchain(old_handle);
            let depth = super::attachment::Attachment::new(
                device.clone(),
                size,
                vk::Format::D32_SFLOAT,
                vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
                vk::ImageAspectFlags::DEPTH,
            )?;
            if let Some(chain) = previous {
                chain.retired = true;
            }
            let handle = device.swap.create_swapchain(&info, None)?;
            let mut chain = Self {
                device,
                handle,
                retired: false,
                format: format.format,
                size,
                capture,
                depth,
                images: Vec::new(),
                views: Vec::new(),
                rendered: Vec::new(),
            };
            chain.images = chain.device.swap.get_swapchain_images(handle)?;
            for &image in &chain.images {
                chain
                    .views
                    .push(view(&chain.device.raw, image, chain.format)?);
                chain.rendered.push(
                    chain
                        .device
                        .raw
                        .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?,
                );
            }
            Ok(chain)
        }
    }
}
impl Drop for Swapchain {
    fn drop(&mut self) {
        unsafe {
            for &s in &self.rendered {
                self.device.raw.destroy_semaphore(s, None)
            }
            for &v in &self.views {
                self.device.raw.destroy_image_view(v, None)
            }
            self.device.swap.destroy_swapchain(self.handle, None);
        }
    }
}
