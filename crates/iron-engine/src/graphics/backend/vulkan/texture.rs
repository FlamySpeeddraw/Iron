use super::{
    BackendError, BackendResult, VulkanBackend, device::Device, resources::Storage, swapchain,
};
use crate::TextureId;
use ash::vk;
use std::rc::Rc;
pub(super) struct Texture {
    device: Rc<Device>,
    pub size: [u32; 2],
    pub initialized: bool,
    pub image: vk::Image,
    memory: vk::DeviceMemory,
    pub view: vk::ImageView,
}
impl Texture {
    pub fn bytes(&self) -> u64 {
        u64::from(self.size[0]) * u64::from(self.size[1]) * 4
    }
    pub fn new(device: Rc<Device>, size: [u32; 2]) -> BackendResult<Self> {
        let [width, height] = size;
        let mut r = Self {
            device,
            size,
            initialized: false,
            image: vk::Image::null(),
            memory: vk::DeviceMemory::null(),
            view: vk::ImageView::null(),
        };
        let raw = &r.device.raw;
        unsafe {
            let format = vk::Format::R8G8B8A8_UNORM;
            let image = vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(
                    vk::ImageUsageFlags::TRANSFER_SRC
                        | vk::ImageUsageFlags::TRANSFER_DST
                        | vk::ImageUsageFlags::STORAGE
                        | vk::ImageUsageFlags::SAMPLED,
                )
                .sharing_mode(vk::SharingMode::EXCLUSIVE);
            r.image = raw.create_image(&image, None)?;
            r.memory = r.device.allocate(
                raw.get_image_memory_requirements(r.image),
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )?;
            raw.bind_image_memory(r.image, r.memory, 0)?;
            r.view = swapchain::view(raw, r.image, format)?;
        }
        Ok(r)
    }
}
impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            let d = &self.device.raw;
            d.destroy_image_view(self.view, None);
            d.destroy_image(self.image, None);
            d.free_memory(self.memory, None);
        }
    }
}
pub(super) enum Transfer<'a> {
    Upload(&'a [u8]),
    Read(&'a mut [u8]),
}
impl VulkanBackend {
    pub(super) fn allocate_texture(&mut self, size: [u32; 2]) -> BackendResult<TextureId> {
        if self.failed {
            return Err(BackendError("Backend requires recreation".into()));
        }
        if size
            .iter()
            .any(|&v| v == 0 || v > self.device.limits.max_image_dimension2_d)
        {
            return Err(BackendError("Invalid RGBA8 dimensions".into()));
        }
        let bytes = u64::from(size[0]) * u64::from(size[1]) * 4;
        if bytes > u64::from(self.device.limits.max_storage_buffer_range) {
            return Err(BackendError("Texture exceeds staging buffer limit".into()));
        }
        if let Some(budget) = self.budget
            && !budget.can_allocate(self.device().resource_statistics(), bytes)
        {
            return Err(BackendError("Texture budget exceeded".into()));
        }
        let n = self
            .next_texture
            .checked_add(1)
            .ok_or_else(|| BackendError("Texture generation overflow".into()))?;
        let id = crate::ResourceId::new(self.owner, n, n);
        self.textures
            .insert(id, Texture::new(self.device.clone(), size)?);
        self.next_texture = n;
        Ok(id)
    }
    pub(super) fn exchange_texture(&mut self, id: TextureId) -> BackendResult<()> {
        let size = self.active()?.resources.texture.size;
        if self.textures.get(&id).map(|t| t.size) != Some(size) {
            return Err(BackendError("Unknown or incompatible texture".into()));
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| BackendError("Resource generation overflow".into()))?;
        self.wait_for_submission()?;
        self.program
            .as_mut()
            .unwrap()
            .resources
            .swap_texture(self.textures.get_mut(&id).unwrap());
        self.generation = generation;
        self.program.as_mut().unwrap().generation = generation;
        Ok(())
    }
    pub(super) fn transfer_texture(
        &mut self,
        id: TextureId,
        transfer: Transfer<'_>,
    ) -> BackendResult<()> {
        let texture = self
            .textures
            .get(&id)
            .ok_or_else(|| BackendError("Unknown texture".into()))?;
        let bytes = texture.bytes() as usize;
        let len = match &transfer {
            Transfer::Upload(data) => data.len(),
            Transfer::Read(data) => {
                if !texture.initialized {
                    return Err(BackendError("Texture has no data".into()));
                }
                data.len()
            }
        };
        if len != bytes {
            return Err(BackendError("Expected complete RGBA8 image".into()));
        }
        self.wait_for_submission()?;
        if let Some(budget) = self.budget
            && !budget.can_allocate(self.device().resource_statistics(), bytes as u64)
        {
            return Err(BackendError("Texture staging budget exceeded".into()));
        }
        let staging = Storage::new(self.device.clone(), bytes)?;
        if let Transfer::Upload(data) = &transfer {
            staging.mapped(bytes, |ptr| unsafe {
                std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, bytes)
            })?;
        }
        let texture = self.textures.get_mut(&id).unwrap();
        let result = self.commands.copy_texture(
            texture,
            staging.buffer,
            matches!(transfer, Transfer::Upload(_)),
        );
        if let Err(error) = result {
            self.failed = true;
            unsafe {
                let _ = self.device.raw.device_wait_idle();
            }
            return Err(error);
        }
        texture.initialized = true;
        if let Transfer::Read(data) = transfer {
            staging.mapped(bytes, |ptr| unsafe {
                std::ptr::copy_nonoverlapping(ptr, data.as_mut_ptr(), bytes)
            })?;
        }
        Ok(())
    }
}
