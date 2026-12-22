use super::{BackendResult, GraphicsApi, VulkanBackend};
use crate::{WindowConfig, core::WindowSurface, platform::EventLoop};

impl GraphicsApi {
    pub(crate) fn create_surface(
        self,
        events: &EventLoop,
        config: WindowConfig,
    ) -> BackendResult<Box<dyn WindowSurface>> {
        self.require()?;
        match self {
            Self::Vulkan => Ok(Box::new(VulkanBackend::managed(events, config)?)),
        }
    }
}
