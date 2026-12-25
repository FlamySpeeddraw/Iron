use super::{BackendError, BackendResult};
use ash::{vk, vk::Handle};
use std::ffi::CString;

pub(super) struct Surface {
    pub loader: ash::khr::surface::Instance,
    pub handle: vk::SurfaceKHR,
    pub instance: ash::Instance,
    _entry: ash::Entry,
    pub validation_enabled: bool,
    debug_utils: bool,
    pub enabled_extensions: Vec<CString>,
}
impl Surface {
    pub fn new(glfw: &glfw::Glfw, window: &glfw::PWindow, debug: bool) -> BackendResult<Self> {
        let entry = unsafe { ash::Entry::load() }.map_err(|e| BackendError(e.to_string()))?;
        let version =
            unsafe { entry.try_enumerate_instance_version() }?.unwrap_or(vk::API_VERSION_1_0);
        if version < vk::API_VERSION_1_3 {
            return Err(BackendError(format!(
                "Vulkan 1.3 loader required, found {}.{}",
                vk::api_version_major(version),
                vk::api_version_minor(version)
            )));
        }
        let names = glfw
            .get_required_instance_extensions()
            .ok_or_else(|| BackendError("Missing Vulkan surface extensions".into()))?;
        let mut names: Vec<_> = names
            .iter()
            .map(|s| CString::new(s.as_str()).unwrap())
            .collect();
        let debug_name = ash::ext::debug_utils::NAME;
        let available = unsafe { entry.enumerate_instance_extension_properties(None) }?;
        let supports = |name: &std::ffi::CStr| {
            available
                .iter()
                .any(|e| e.extension_name_as_c_str().ok() == Some(name))
        };
        for name in &names {
            if !supports(name) {
                return Err(BackendError(format!(
                    "Required Vulkan surface extension unavailable: {}",
                    name.to_string_lossy()
                )));
            }
        }
        let portability = ash::khr::portability_enumeration::NAME;
        let mut flags = vk::InstanceCreateFlags::empty();
        if supports(portability) {
            flags |= vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR;
            if !names.iter().any(|s| s.as_c_str() == portability) {
                names.push(portability.to_owned());
            }
        }
        let debug_utils = supports(debug_name);
        if debug_utils && !names.iter().any(|s| s.as_c_str() == debug_name) {
            names.push(debug_name.to_owned());
        }
        let extensions: Vec<_> = names.iter().map(|n| n.as_ptr()).collect();
        let app = vk::ApplicationInfo::default()
            .application_name(c"Iron")
            .api_version(vk::API_VERSION_1_3);
        let validation = c"VK_LAYER_KHRONOS_validation";
        let validation_enabled = debug
            && unsafe { entry.enumerate_instance_layer_properties() }?
                .iter()
                .any(|layer| layer.layer_name_as_c_str().ok() == Some(validation));
        if debug && !validation_enabled {
            eprintln!(
                "VK_LAYER_KHRONOS_validation unavailable. Continuing without validation layers."
            )
        }
        let layers = [validation.as_ptr()];
        let create = vk::InstanceCreateInfo::default()
            .flags(flags)
            .enabled_layer_names(if validation_enabled { &layers } else { &[] })
            .application_info(&app)
            .enabled_extension_names(&extensions);
        let instance = unsafe { entry.create_instance(&create, None) }?;
        let loader = ash::khr::surface::Instance::new(&entry, &instance);
        let mut surface = Self {
            loader,
            handle: vk::SurfaceKHR::null(),
            instance,
            _entry: entry,
            enabled_extensions: names,
            validation_enabled,
            debug_utils,
        };
        let status = unsafe {
            window.create_window_surface(
                surface.instance.handle().as_raw() as _,
                std::ptr::null(),
                std::ptr::from_mut(&mut surface.handle).cast(),
            )
        };
        if status != 0 {
            return Err(vk::Result::from_raw(status).into());
        }
        Ok(surface)
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() {
                self.loader.destroy_surface(self.handle, None)
            }
            self.instance.destroy_instance(None);
        }
    }
}
pub(super) struct Device {
    pub surface: Surface,
    pub physical: vk::PhysicalDevice,
    pub raw: ash::Device,
    pub markers: Option<ash::ext::debug_utils::Device>,
    pub family: u32,
    pub queue: vk::Queue,
    pub swap: ash::khr::swapchain::Device,
    pub limits: vk::PhysicalDeviceLimits,
    pub bc: bool,
    pub tessellation: bool,
    pub name: String,
    pub timestamp_bits: u32,
    pub portability_subset: bool,
    pub enabled_extensions: Vec<&'static std::ffi::CStr>,
}
impl Device {
    pub fn new(surface: Surface) -> BackendResult<Self> {
        let instance = &surface.instance;
        unsafe {
            let mut devices = instance.enumerate_physical_devices()?;
            devices.sort_by_key(|&p| {
                instance.get_physical_device_properties(p).device_type
                    != vk::PhysicalDeviceType::DISCRETE_GPU
            });
            for physical in devices {
                let props = instance.get_physical_device_properties(physical);
                if props.api_version < vk::API_VERSION_1_3 {
                    continue;
                }
                let mut features = vk::PhysicalDeviceVulkan13Features::default();
                instance.get_physical_device_features2(
                    physical,
                    &mut vk::PhysicalDeviceFeatures2::default().push_next(&mut features),
                );
                if features.dynamic_rendering == 0
                    || !instance
                        .get_physical_device_format_properties(physical, vk::Format::D32_SFLOAT)
                        .optimal_tiling_features
                        .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
                {
                    continue;
                }
                let available = instance.enumerate_device_extension_properties(physical)?;
                let supports = |name: &std::ffi::CStr| {
                    available
                        .iter()
                        .any(|e| e.extension_name_as_c_str().ok() == Some(name))
                };
                let portability_subset = supports(ash::khr::portability_subset::NAME);
                if !supports(ash::khr::swapchain::NAME) {
                    continue;
                }
                let formats = instance
                    .get_physical_device_format_properties(physical, vk::Format::R8G8B8A8_UNORM);
                if !formats.optimal_tiling_features.contains(
                    vk::FormatFeatureFlags::TRANSFER_SRC
                        | vk::FormatFeatureFlags::TRANSFER_DST
                        | vk::FormatFeatureFlags::STORAGE_IMAGE
                        | vk::FormatFeatureFlags::SAMPLED_IMAGE,
                ) {
                    continue;
                }
                for (index, f) in instance
                    .get_physical_device_queue_family_properties(physical)
                    .iter()
                    .enumerate()
                {
                    let family = index as u32;
                    if !f
                        .queue_flags
                        .contains(vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE)
                        || !surface.loader.get_physical_device_surface_support(
                            physical,
                            family,
                            surface.handle,
                        )?
                    {
                        continue;
                    }
                    let queues = [vk::DeviceQueueCreateInfo::default()
                        .queue_family_index(family)
                        .queue_priorities(&[1.0])];
                    let mut enabled_extensions = vec![ash::khr::swapchain::NAME];
                    if portability_subset {
                        enabled_extensions.push(ash::khr::portability_subset::NAME);
                    }
                    let extensions: Vec<_> =
                        enabled_extensions.iter().map(|n| n.as_ptr()).collect();
                    let mut enabled =
                        vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true);
                    let supported = instance.get_physical_device_features(physical);
                    if supported.robust_buffer_access == 0
                        || supported.draw_indirect_first_instance == 0
                    {
                        continue;
                    }
                    let tessellation = supported.tessellation_shader != 0
                        && props.limits.max_tessellation_patch_size >= 3
                        && props.limits.max_tessellation_generation_level > 0
                        && props.limits.max_per_stage_descriptor_storage_buffers > 0;
                    let bc = supported.texture_compression_bc != 0;
                    let core = vk::PhysicalDeviceFeatures::default()
                        .texture_compression_bc(bc)
                        .tessellation_shader(tessellation)
                        .robust_buffer_access(true)
                        .draw_indirect_first_instance(true);
                    let info = vk::DeviceCreateInfo::default()
                        .enabled_features(&core)
                        .queue_create_infos(&queues)
                        .enabled_extension_names(&extensions)
                        .push_next(&mut enabled);
                    let raw = instance.create_device(physical, &info, None)?;
                    let swap = ash::khr::swapchain::Device::new(instance, &raw);
                    let queue = raw.get_device_queue(family, 0);
                    let markers = if surface.debug_utils {
                        super::markers::load(instance, &raw)
                    } else {
                        None
                    };
                    let name = props
                        .device_name_as_c_str()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned();
                    return Ok(Self {
                        surface,
                        markers,
                        physical,
                        raw,
                        family,
                        queue,
                        swap,
                        limits: props.limits,
                        bc,
                        tessellation,
                        name,
                        timestamp_bits: f.timestamp_valid_bits,
                        portability_subset,
                        enabled_extensions,
                    });
                }
            }
        }
        Err(BackendError("Vulkan 1.3 requires robust buffer access, indirect first instance, dynamic rendering, D32 depth, RGBA8 storage and a graphics/compute/present queue".into()))
    }
    pub fn allocate(
        &self,
        req: vk::MemoryRequirements,
        flags: vk::MemoryPropertyFlags,
    ) -> BackendResult<vk::DeviceMemory> {
        unsafe {
            let props = self
                .surface
                .instance
                .get_physical_device_memory_properties(self.physical);
            let index = (0..props.memory_type_count)
                .find(|&i| {
                    req.memory_type_bits & (1 << i) != 0
                        && props.memory_types[i as usize]
                            .property_flags
                            .contains(flags)
                })
                .ok_or_else(|| BackendError("No compatible Vulkan memory type".into()))?;
            Ok(self.raw.allocate_memory(
                &vk::MemoryAllocateInfo::default()
                    .allocation_size(req.size)
                    .memory_type_index(index),
                None,
            )?)
        }
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        unsafe { self.raw.destroy_device(None) }
    }
}
