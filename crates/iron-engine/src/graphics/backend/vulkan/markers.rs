use super::{
    BackendError, BackendResult, Device, FramePlan, GraphicsResourceBackend, VulkanBackend,
};
use crate::{
    DebugLabel, RenderPassKind, ShaderStorageBufferId, TextureId,
    backend::markers::{label_name, unavailable},
};
use ash::{ext::debug_utils, vk};
use std::ffi::CStr;

pub(super) fn load(instance: &ash::Instance, raw: &ash::Device) -> Option<debug_utils::Device> {
    let functions = [
        c"vkSetDebugUtilsObjectNameEXT",
        c"vkQueueBeginDebugUtilsLabelEXT",
        c"vkQueueEndDebugUtilsLabelEXT",
        c"vkQueueInsertDebugUtilsLabelEXT",
        c"vkCmdBeginDebugUtilsLabelEXT",
        c"vkCmdEndDebugUtilsLabelEXT",
        c"vkCmdInsertDebugUtilsLabelEXT",
    ];
    functions
        .iter()
        .all(|name| unsafe { instance.get_device_proc_addr(raw.handle(), name.as_ptr()) }.is_some())
        .then(|| debug_utils::Device::new(instance, raw))
}

pub(super) fn native(label: &DebugLabel) -> vk::DebugUtilsLabelEXT<'_> {
    vk::DebugUtilsLabelEXT::default()
        .label_name(&label.text)
        .color(label.color())
}

pub(super) struct Region<'a> {
    utils: &'a debug_utils::Device,
    command: vk::CommandBuffer,
}
impl Drop for Region<'_> {
    fn drop(&mut self) {
        unsafe { self.utils.cmd_end_debug_utils_label(self.command) }
    }
}

impl Device {
    pub fn debug_utils(&self) -> BackendResult<&debug_utils::Device> {
        self.markers.as_ref().ok_or_else(unavailable)
    }
    pub fn name<T: vk::Handle>(&self, handle: T, name: &CStr) -> BackendResult<()> {
        let info = vk::DebugUtilsObjectNameInfoEXT::default()
            .object_handle(handle)
            .object_name(name);
        unsafe { self.debug_utils()?.set_debug_utils_object_name(&info) }?;
        Ok(())
    }
    pub fn region(
        &self,
        command: vk::CommandBuffer,
        name: &CStr,
        color: [f32; 4],
    ) -> Option<Region<'_>> {
        let utils = self.markers.as_ref()?;
        let info = vk::DebugUtilsLabelEXT::default()
            .label_name(name)
            .color(color);
        unsafe { utils.cmd_begin_debug_utils_label(command, &info) }
        Some(Region { utils, command })
    }
    pub fn command_marker(&self, command: vk::CommandBuffer, name: &CStr) {
        if let Some(utils) = &self.markers {
            let info = vk::DebugUtilsLabelEXT::default()
                .label_name(name)
                .color([0.3, 0.9, 0.65, 1.]);
            unsafe { utils.cmd_insert_debug_utils_label(command, &info) }
        }
    }
}

impl VulkanBackend {
    pub(super) fn name_texture(&mut self, id: TextureId, name: &str) -> BackendResult<()> {
        let name = label_name(name)?;
        let texture = if self.resources().is_some_and(|r| r.texture == id) {
            self.active()?;
            &mut self.program.as_mut().unwrap().resources.texture
        } else {
            self.textures
                .get_mut(&id)
                .ok_or_else(|| BackendError("Unknown texture".into()))?
        };
        texture.set_label(name)
    }
    pub(super) fn name_storage(&self, id: ShaderStorageBufferId, name: &str) -> BackendResult<()> {
        let name = label_name(name)?;
        let storage = if self.resources().is_some_and(|r| r.storage == id) {
            &self.active()?.resources.storage
        } else {
            self.buffers
                .get(&id)
                .ok_or_else(|| BackendError("Unknown storage buffer".into()))?
        };
        self.device.name(storage.buffer, &name)
    }
}

pub(super) fn pass_labels(plan: &FramePlan, enabled: bool) -> Vec<DebugLabel> {
    if !enabled {
        return Vec::new();
    }
    plan.passes()
        .enumerate()
        .map(|(index, kind)| {
            let color = match kind {
                RenderPassKind::Graphics => [0.1, 0.65, 1., 1.],
                RenderPassKind::Compute => [0.55, 0.35, 1., 1.],
                RenderPassKind::Transfer => [1., 0.62, 0.12, 1.],
                RenderPassKind::Present => [0.25, 0.9, 0.5, 1.],
            };
            DebugLabel::new(plan.pass_name(index).unwrap_or_default(), color)
                .unwrap_or_else(|_| DebugLabel::new(&format!("Pass {index}"), color).unwrap())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::FrameProgram;

    #[test]
    fn labels_match_compiled_execution_order() -> BackendResult<()> {
        let desc = FrameProgram {
            compute: "@compute @workgroup_size(1) fn main() {}",
            vertex: "",
            fragment: "",
            image_size: [8, 4],
            buffer_bytes: 16,
            workgroups: [1; 3],
        };
        let plan = FramePlan::from_graph(&desc, desc.hdr_graph()?)?;
        assert!(pass_labels(&plan, false).is_empty());
        let labels = pass_labels(&plan, true);
        assert_eq!(labels.len(), plan.compiled().pass_count());
        assert_ne!(labels[0].color(), labels[plan.scene_index()].color());
        for (i, label) in labels.iter().enumerate() {
            assert_eq!(Some(label.name()), plan.pass_name(i));
            assert_eq!(native(label).color, label.color());
        }
        Ok(())
    }
}
