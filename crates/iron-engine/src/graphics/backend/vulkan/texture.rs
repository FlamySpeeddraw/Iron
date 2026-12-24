use super::{
    BackendError, BackendResult, VulkanBackend, device::Device, resources::Storage, swapchain,
};
use crate::{SampledFormat, SampledTexture, TextureId};
use ash::vk;
use std::rc::Rc;

fn native(format: SampledFormat) -> vk::Format {
    match format {
        SampledFormat::Bc1 => vk::Format::BC1_RGBA_UNORM_BLOCK,
        SampledFormat::Bc3 => vk::Format::BC3_UNORM_BLOCK,
        SampledFormat::Rgba8 => vk::Format::R8G8B8A8_UNORM,
    }
}
fn sampled_usage() -> vk::ImageUsageFlags {
    vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED
}

pub(super) struct Texture {
    device: Rc<Device>,
    pub size: [u32; 2],
    pub sampled: Option<SampledFormat>,
    pub levels: u32,
    pub initialized: bool,
    pub label: Option<std::ffi::CString>,
    pub image: vk::Image,
    memory: vk::DeviceMemory,
    pub view: vk::ImageView,
}
impl Texture {
    pub fn set_label(&mut self, name: std::ffi::CString) -> BackendResult<()> {
        self.device.name(self.image, &name)?;
        self.device.name(self.view, &name)?;
        self.label = Some(name);
        Ok(())
    }
    pub fn bytes(&self) -> u64 {
        (0..self.levels)
            .map(|i| {
                self.sampled
                    .unwrap_or(SampledFormat::Rgba8)
                    .bytes(self.size.map(|x| (x >> i).max(1)))
            })
            .sum()
    }
    pub fn new(device: Rc<Device>, size: [u32; 2]) -> BackendResult<Self> {
        Self::create(device, size, None)
    }
    fn create(
        device: Rc<Device>,
        size: [u32; 2],
        source: Option<&SampledTexture>,
    ) -> BackendResult<Self> {
        let sampled = source.map(SampledTexture::format);
        let levels = source.map_or(1, SampledTexture::levels);
        let [width, height] = size;
        let mut r = Self {
            device,
            size,
            initialized: false,
            label: None,
            sampled,
            levels,
            image: vk::Image::null(),
            memory: vk::DeviceMemory::null(),
            view: vk::ImageView::null(),
        };
        let raw = &r.device.raw;
        unsafe {
            let format = native(sampled.unwrap_or(SampledFormat::Rgba8));
            let image = vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                })
                .mip_levels(levels)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(if sampled.is_some() {
                    sampled_usage()
                } else {
                    sampled_usage()
                        | vk::ImageUsageFlags::TRANSFER_SRC
                        | vk::ImageUsageFlags::STORAGE
                })
                .sharing_mode(vk::SharingMode::EXCLUSIVE);
            r.image = raw.create_image(&image, None)?;
            r.memory = r.device.allocate(
                raw.get_image_memory_requirements(r.image),
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )?;
            raw.bind_image_memory(r.image, r.memory, 0)?;
            r.view = swapchain::view_levels(raw, r.image, format, levels)?;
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
    Sampled(&'a [u8]),
    Upload(&'a [u8]),
    Read(&'a mut [u8]),
}
impl VulkanBackend {
    pub(super) fn supports_image(&self, texture: &SampledTexture) -> bool {
        if texture.format() != SampledFormat::Rgba8 && !self.device.bc {
            return false;
        }
        let [w, h] = texture.size();
        unsafe {
            self.device
                .surface
                .instance
                .get_physical_device_image_format_properties(
                    self.device.physical,
                    native(texture.format()),
                    vk::ImageType::TYPE_2D,
                    vk::ImageTiling::OPTIMAL,
                    sampled_usage(),
                    vk::ImageCreateFlags::empty(),
                )
        }
        .is_ok_and(|p| {
            w <= p.max_extent.width
                && h <= p.max_extent.height
                && texture.levels() <= p.max_mip_levels
                && texture.data().len() as u64 <= p.max_resource_size
        })
    }
    pub(super) fn allocate_texture(&mut self, size: [u32; 2]) -> BackendResult<TextureId> {
        self.allocate_image(size, None)
    }
    pub(super) fn allocate_image(
        &mut self,
        size: [u32; 2],
        source: Option<&SampledTexture>,
    ) -> BackendResult<TextureId> {
        if self.failure.is_some() {
            return Err(BackendError("Backend requires recreation".into()));
        }
        if size
            .iter()
            .any(|&v| v == 0 || v > self.device.limits.max_image_dimension2_d)
        {
            return Err(BackendError("Invalid RGBA8 dimensions".into()));
        }
        let bytes = source.map_or_else(
            || SampledFormat::Rgba8.bytes(size),
            |s| s.data().len() as u64,
        );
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
            .insert(id, Texture::create(self.device.clone(), size, source)?);
        self.next_texture = n;
        Ok(id)
    }
    pub(super) fn exchange_texture(&mut self, id: TextureId) -> BackendResult<()> {
        let size = self.active()?.resources.texture.size;
        if self.active()?.resources.sampled.is_some()
            || self
                .textures
                .get(&id)
                .filter(|t| t.sampled.is_none())
                .map(|t| t.size)
                != Some(size)
        {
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
        if texture.sampled.is_some() != matches!(transfer, Transfer::Sampled(_)) {
            return Err(BackendError("Incompatible texture transfer".into()));
        }
        let bytes = texture.bytes() as usize;
        let len = match &transfer {
            Transfer::Upload(data) | Transfer::Sampled(data) => data.len(),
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
        if let Transfer::Upload(data) | Transfer::Sampled(data) = &transfer {
            staging.mapped(bytes, |ptr| unsafe {
                std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, bytes)
            })?;
        }
        let texture = self.textures.get_mut(&id).unwrap();
        let result = self
            .commands
            .submit_texture(
                texture,
                staging.buffer,
                !matches!(transfer, Transfer::Read(_)),
            )
            .and_then(|()| self.commands.wait());
        if let Err(error) = result {
            self.failure = Some(error.to_string());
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
