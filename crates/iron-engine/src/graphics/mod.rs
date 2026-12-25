pub mod backend;
mod debug_draw;
pub use debug_draw::{DebugDraw, DebugLine};
#[cfg(feature = "vulkan")]
#[path = "renderer/render_context.rs"]
mod render_context;
#[cfg(feature = "vulkan")]
pub use render_context::RenderContext;
#[cfg(feature = "vulkan")]
pub mod camera;
#[cfg(feature = "vulkan")]
pub mod culling;
pub mod geometry;
pub mod lighting;
pub mod pbr;
mod performance_overlay;
pub use performance_overlay::PerformanceOverlay;
pub mod render_graph;
pub mod shaders;
#[cfg(feature = "vulkan")]
pub mod tessellation;
#[path = "textures/texture_format.rs"]
mod texture_format;
pub mod viewport;
pub use texture_format::TextureFormat;
#[path = "synchronization/barrier.rs"]
mod barrier;
pub use barrier::{ResourceBarrier, ResourceState};
#[path = "resources/inspector.rs"]
mod inspector;
#[path = "resources/resource_budget.rs"]
mod resource_budget;
pub use inspector::{DeviceResource, ResourceInventory, ResourceStatus};
#[path = "resources/resource_statistics.rs"]
mod resource_statistics;
pub use resource_budget::ResourceBudget;
pub use resource_statistics::ResourceStatistics;
#[path = "resources/gpu_submission_statistics.rs"]
mod gpu_submission_statistics;
pub use gpu_submission_statistics::GpuSubmissionStatistics;
#[path = "renderer/graphics_device.rs"]
mod graphics_device;
#[cfg(feature = "vulkan")]
pub(crate) use graphics_device::DeviceMetrics;
pub use graphics_device::GraphicsDevice;
#[path = "resources/resource_id.rs"]
mod resource_id;
#[cfg(feature = "vulkan")]
pub(crate) use resource_id::RendererId;
pub use resource_id::ResourceId;
#[path = "buffers/storage_id.rs"]
mod storage_id;
pub use storage_id::{ShaderStorageBufferId, ShaderStorageBufferResource};
#[path = "textures/texture.rs"]
mod texture;
pub use texture::{TextureId, TextureResource};
