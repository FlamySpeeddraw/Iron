use super::{BackendError, BackendResult, FrameProgram, device::Device, texture::Texture};
use ash::vk;
use std::rc::Rc;
pub(super) struct Resources {
    device: Rc<Device>,
    pub storage: Storage,
    pub texture: Texture,
    pub sampled: Option<crate::TextureId>,
    pub layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    pub set: vk::DescriptorSet,
    pub composite: Vec<vk::DescriptorSet>,
}
impl Resources {
    pub fn new(
        device: Rc<Device>,
        desc: &FrameProgram<'_>,
        post_count: usize,
    ) -> BackendResult<Self> {
        let [width, height] = desc.image_size;
        if width.max(height) > device.limits.max_image_dimension2_d
            || desc.buffer_bytes > device.limits.max_storage_buffer_range as usize
            || desc
                .workgroups
                .iter()
                .zip(device.limits.max_compute_work_group_count)
                .any(|(&n, max)| n > max)
        {
            return Err(BackendError(
                "Vulkan resource or dispatch limit exceeded".into(),
            ));
        }
        let mut r = Self {
            storage: Storage::new(device.clone(), desc.buffer_bytes)?,
            sampled: None,
            texture: Texture::new(device.clone(), desc.image_size)?,
            device,
            layout: vk::DescriptorSetLayout::null(),
            pool: vk::DescriptorPool::null(),
            set: vk::DescriptorSet::null(),
            composite: Vec::new(),
        };
        let raw = &r.device.raw;
        unsafe {
            let kinds = [
                vk::DescriptorType::STORAGE_BUFFER,
                vk::DescriptorType::STORAGE_IMAGE,
                vk::DescriptorType::SAMPLED_IMAGE,
            ];
            let bindings = [0, 1, 2, 3, 4].map(|i| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(i)
                    .descriptor_type(kinds[i.min(2) as usize])
                    .descriptor_count(1)
                    .stage_flags(if i == 0 {
                        vk::ShaderStageFlags::VERTEX
                            | if r.device.tessellation {
                                vk::ShaderStageFlags::TESSELLATION_CONTROL
                                    | vk::ShaderStageFlags::TESSELLATION_EVALUATION
                            } else {
                                vk::ShaderStageFlags::empty()
                            }
                            | vk::ShaderStageFlags::COMPUTE
                            | vk::ShaderStageFlags::FRAGMENT
                    } else if i == 1 {
                        vk::ShaderStageFlags::COMPUTE
                    } else if i == 2 {
                        vk::ShaderStageFlags::COMPUTE | vk::ShaderStageFlags::FRAGMENT
                    } else {
                        vk::ShaderStageFlags::FRAGMENT
                    })
            });
            r.layout = raw.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            let count = u32::try_from(post_count + 1)
                .ok()
                .filter(|n| *n <= u32::MAX / 3)
                .ok_or_else(|| BackendError("Too many graphics stages".into()))?;
            let sizes = kinds.map(|ty| vk::DescriptorPoolSize {
                ty,
                descriptor_count: if ty == vk::DescriptorType::SAMPLED_IMAGE {
                    3 * count
                } else {
                    count
                },
            });
            r.pool = raw.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .max_sets(count)
                    .pool_sizes(&sizes),
                None,
            )?;
            let mut sets = raw.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(r.pool)
                    .set_layouts(&vec![r.layout; count as usize]),
            )?;
            r.set = sets.pop().unwrap();
            r.composite = sets;
            let storage = [vk::DescriptorBufferInfo::default()
                .buffer(r.storage.buffer)
                .range(r.storage.size as u64)];
            let info = [vk::DescriptorImageInfo::default()
                .image_view(r.texture.view)
                .image_layout(vk::ImageLayout::GENERAL)];
            let write = |i: usize| {
                vk::WriteDescriptorSet::default()
                    .dst_set(r.set)
                    .dst_binding(i as u32)
                    .descriptor_type(kinds[i])
            };
            raw.update_descriptor_sets(
                &[
                    write(0).buffer_info(&storage),
                    write(1).image_info(&info),
                    write(2).image_info(&info),
                ],
                &[],
            );
        }
        if r.device.markers.is_some() {
            r.device.name(r.storage.buffer, c"Frame storage")?;
            r.device.name(r.texture.image, c"Frame image")?;
            r.device.name(r.texture.view, c"Frame image view")?;
            r.device.name(r.set, c"Frame resources")?;
        }
        Ok(r)
    }
    pub fn bind_sampled(&mut self, texture: Option<(crate::TextureId, vk::ImageView)>) {
        let view = texture.map_or(self.texture.view, |(_, view)| view);
        let info = [vk::DescriptorImageInfo::default()
            .image_view(view)
            .image_layout(vk::ImageLayout::GENERAL)];
        let write = vk::WriteDescriptorSet::default()
            .dst_set(self.set)
            .dst_binding(2)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .image_info(&info);
        unsafe { self.device.raw.update_descriptor_sets(&[write], &[]) }
        self.sampled = texture.map(|(id, _)| id);
    }
    pub fn swap_texture(&mut self, other: &mut Texture) {
        std::mem::swap(&mut self.texture, other);
        let info = [vk::DescriptorImageInfo::default()
            .image_view(self.texture.view)
            .image_layout(vk::ImageLayout::GENERAL)];
        let writes = [
            (1, vk::DescriptorType::STORAGE_IMAGE),
            (2, vk::DescriptorType::SAMPLED_IMAGE),
        ]
        .map(|(binding, kind)| {
            vk::WriteDescriptorSet::default()
                .dst_set(self.set)
                .dst_binding(binding)
                .descriptor_type(kind)
                .image_info(&info)
        });
        unsafe {
            self.device.raw.update_descriptor_sets(&writes, &[]);
        }
    }
    pub fn create_targets(
        &self,
        size: vk::Extent2D,
        plan: &super::FramePlan,
    ) -> BackendResult<super::graph_targets::GraphTargets> {
        let allocated = super::graph_targets::GraphTargets::new(self.device.clone(), plan, size)?;
        self.bind_targets(&allocated, plan);
        Ok(allocated)
    }
    pub fn bind_targets(
        &self,
        allocated: &super::graph_targets::GraphTargets,
        plan: &super::FramePlan,
    ) {
        let targets = &allocated.colors;
        for (i, (&set, &[a, b])) in self
            .composite
            .iter()
            .zip(plan.intermediate_inputs())
            .enumerate()
        {
            let history = allocated
                .history
                .as_ref()
                .filter(|(index, _)| *index == i + 1)
                .map_or(targets[a].view, |(_, image)| image.view);
            self.bind_hdr(set, targets[a].view, targets[b].view, history);
            if plan
                .targets()
                .get(i + 1)
                .is_some_and(|t| t.writer.is_compute())
            {
                let output = [vk::DescriptorImageInfo::default()
                    .image_view(targets[i + 1].view)
                    .image_layout(vk::ImageLayout::GENERAL)];
                let write = vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::STORAGE_IMAGE)
                    .image_info(&output);
                unsafe {
                    self.device.raw.update_descriptor_sets(&[write], &[]);
                }
            }
        }
    }
    fn bind_hdr(
        &self,
        set: vk::DescriptorSet,
        view: vk::ImageView,
        second: vk::ImageView,
        history: vk::ImageView,
    ) {
        let image = [vk::DescriptorImageInfo::default()
            .image_view(view)
            .image_layout(vk::ImageLayout::GENERAL)];
        let buffer = [vk::DescriptorBufferInfo::default()
            .buffer(self.storage.buffer)
            .range(self.storage.size as u64)];
        let second = [image[0].image_view(second)];
        let history = [image[0].image_view(history)];
        let write = vk::WriteDescriptorSet::default().dst_set(set);
        unsafe {
            self.device.raw.update_descriptor_sets(
                &[
                    write
                        .dst_binding(2)
                        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                        .image_info(&image),
                    write
                        .dst_binding(3)
                        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                        .image_info(&second),
                    write
                        .dst_binding(4)
                        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                        .image_info(&history),
                    write
                        .dst_binding(0)
                        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                        .buffer_info(&buffer),
                ],
                &[],
            );
        }
    }
    pub fn swap_storage(&mut self, other: &mut Storage) {
        std::mem::swap(&mut self.storage, other);
        let info = [vk::DescriptorBufferInfo::default()
            .buffer(self.storage.buffer)
            .range(self.storage.size as u64)];
        let writes = std::iter::once(self.set)
            .chain(self.composite.iter().copied())
            .map(|set| {
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(&info)
            })
            .collect::<Vec<_>>();
        unsafe {
            self.device.raw.update_descriptor_sets(&writes, &[]);
        }
    }
}
impl Drop for Resources {
    fn drop(&mut self) {
        unsafe {
            let d = &self.device.raw;
            d.destroy_descriptor_pool(self.pool, None);
            d.destroy_descriptor_set_layout(self.layout, None);
        }
    }
}

pub(super) struct Storage {
    device: Rc<Device>,
    pub buffer: vk::Buffer,
    buffer_memory: vk::DeviceMemory,
    pub size: usize,
}
impl Storage {
    pub fn new(device: Rc<Device>, size: usize) -> BackendResult<Self> {
        Self::with_usage(
            device,
            size,
            vk::BufferUsageFlags::STORAGE_BUFFER
                | vk::BufferUsageFlags::INDIRECT_BUFFER
                | vk::BufferUsageFlags::INDEX_BUFFER
                | vk::BufferUsageFlags::TRANSFER_SRC
                | vk::BufferUsageFlags::TRANSFER_DST,
        )
    }
    pub fn with_usage(
        device: Rc<Device>,
        size: usize,
        usage: vk::BufferUsageFlags,
    ) -> BackendResult<Self> {
        if size == 0
            || !size.is_multiple_of(4)
            || size > device.limits.max_storage_buffer_range as usize
        {
            return Err(BackendError("Invalid storage buffer size".into()));
        }
        let mut r = Self {
            device,
            buffer: vk::Buffer::null(),
            buffer_memory: vk::DeviceMemory::null(),
            size,
        };
        let raw = &r.device.raw;
        unsafe {
            let buffer = vk::BufferCreateInfo::default()
                .size(r.size as u64 + 4)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE);
            r.buffer = raw.create_buffer(&buffer, None)?;
            r.buffer_memory = r.device.allocate(
                raw.get_buffer_memory_requirements(r.buffer),
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            raw.bind_buffer_memory(r.buffer, r.buffer_memory, 0)?;
            r.mapped(r.size, |p| std::ptr::write_bytes(p, 0, r.size))?;
        }
        Ok(r)
    }
    pub fn mapped(&self, len: usize, operation: impl FnOnce(*mut u8)) -> BackendResult<()> {
        if len == 0 || len > self.size {
            return Err(BackendError("Storage range out of bounds".into()));
        }
        unsafe {
            let ptr = self.device.raw.map_memory(
                self.buffer_memory,
                0,
                self.size as u64 + 4,
                vk::MemoryMapFlags::empty(),
            )?;
            operation(ptr.cast());
            self.device.raw.unmap_memory(self.buffer_memory);
        }
        Ok(())
    }
}
impl Drop for Storage {
    fn drop(&mut self) {
        unsafe {
            let d = &self.device.raw;
            d.destroy_buffer(self.buffer, None);
            d.free_memory(self.buffer_memory, None);
        }
    }
}
