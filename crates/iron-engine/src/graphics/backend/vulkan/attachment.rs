use super::{BackendResult, device::Device};
use ash::vk;
use std::rc::Rc;

pub(super) struct Attachment {
    device: Rc<Device>,
    pub size: vk::Extent2D,
    pub image: vk::Image,
    pub view: vk::ImageView,
    memory: vk::DeviceMemory,
}
impl Attachment {
    pub fn new(
        device: Rc<Device>,
        size: vk::Extent2D,
        format: vk::Format,
        usage: vk::ImageUsageFlags,
        aspect: vk::ImageAspectFlags,
    ) -> BackendResult<Self> {
        let mut a = Self {
            device,
            size,
            image: vk::Image::null(),
            view: vk::ImageView::null(),
            memory: vk::DeviceMemory::null(),
        };
        let d = &a.device.raw;
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: size.width,
                height: size.height,
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(usage);
        unsafe {
            a.image = d.create_image(&info, None)?;
            a.memory = a.device.allocate(
                d.get_image_memory_requirements(a.image),
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )?;
            d.bind_image_memory(a.image, a.memory, 0)?;
            a.view = d.create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(a.image)
                    .format(format)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .subresource_range(super::swapchain::color_range().aspect_mask(aspect)),
                None,
            )?;
        }
        Ok(a)
    }
}
impl Drop for Attachment {
    fn drop(&mut self) {
        unsafe {
            let d = &self.device.raw;
            d.destroy_image_view(self.view, None);
            d.destroy_image(self.image, None);
            d.free_memory(self.memory, None);
        }
    }
}
