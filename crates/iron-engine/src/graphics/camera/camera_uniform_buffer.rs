use crate::UniformBufferId;

use super::CameraUniformData;

pub(crate) struct CameraUniformBuffer {
    pub(crate) id: UniformBufferId,
    pub(crate) last_data: Option<CameraUniformData>,
}

impl CameraUniformBuffer {
    pub(crate) const BINDING: u32 = 0;
    pub(crate) const BLOCK_NAME: &'static str = "CameraData";

    pub(crate) fn new(id: UniformBufferId) -> Self {
        Self {
            id,
            last_data: None,
        }
    }

    pub(crate) fn needs_update(&self, data: &CameraUniformData) -> bool {
        self.last_data.as_ref() != Some(data)
    }

    pub(crate) fn set_data(&mut self, data: CameraUniformData) {
        self.last_data = Some(data);
    }
}
