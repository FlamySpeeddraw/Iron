use super::BackendError;

impl From<ash::vk::Result> for BackendError {
    fn from(error: ash::vk::Result) -> Self {
        Self(format!("Vulkan: {error:?}"))
    }
}
