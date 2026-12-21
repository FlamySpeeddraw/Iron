pub mod bloom;
pub mod buffers;
pub mod camera;
pub mod compute;
pub mod culling;
pub mod framebuffers;
pub mod geometry;
pub mod hdr;
pub mod ibl;
pub mod instancing;
pub mod lighting;
pub mod materials;
pub mod memory;
pub mod models;
pub mod pbr;
pub mod pipelines;
pub mod post_processing;
pub mod render_graph;
pub mod render_queue;
pub mod render_targets;
pub mod renderer;
pub mod resources;
pub mod samplers;
pub mod shaders;
pub mod shadows;
pub mod shared_context;
pub mod skybox;
pub mod textures;
pub mod viewport;

pub use bloom::GraphBloom;
pub use hdr::GraphToneMapping;

pub(crate) use renderer::Renderer;

pub use renderer::{
    BlendMode, CullMode, DepthFunction, FrontFace, GraphicsCapabilities, GraphicsDevice,
    OpenGlVersion, PolygonMode, RenderContext, RenderState,
};

pub use memory::{
    AllocationStrategy, GpuAllocationId, GpuAllocationInfo, GpuHeapDescriptor, GpuHeapId,
    GpuHeapKind, GpuHeapStatistics, GpuMemoryType,
};
pub use pipelines::{PipelineCacheStatistics, PipelineDescriptor, PipelineId, PipelineResource};
pub use resources::ResourceId;

pub use buffers::{
    BufferUsage, ShaderStorageBufferId, ShaderStorageBufferResource, UniformBufferId,
    UniformBufferResource, VertexBufferId, VertexBufferResource,
};

pub use geometry::{
    MeshId, MeshResource, VertexArrayId, VertexArrayResource, VertexAttribute, VertexLayout,
};

pub use shaders::{
    ShaderCacheStatistics, ShaderId, ShaderLanguage, ShaderPermutations, ShaderResource,
    ShaderVariant, UniformBlockInfo, UniformInfo, UniformType, UniformValue,
};

pub use materials::{MaterialId, MaterialResource, MaterialTexture};

pub use camera::{
    Camera, CameraController, FpsCameraBindings, FpsCameraConfig, FpsCameraController, Projection,
};

pub use textures::{
    TextureConfig, TextureFormat, TextureId, TextureMagFilter, TextureMinFilter, TextureResource,
    TextureWrap,
};

pub use samplers::{SamplerConfig, SamplerId, SamplerResource};

pub use lighting::{DirectionalLight, LightAttenuation, PointLight, SpotLight};

pub use models::{
    ModelData, ModelId, ModelMaterialData, ModelMeshData, ModelResource, ModelVertex, ObjLoader,
};

pub use textures::{CubemapFace, CubemapId, CubemapResource};

pub use skybox::Skybox;

pub use framebuffers::{
    FramebufferConfig, FramebufferId, FramebufferResource, RenderbufferFormat, RenderbufferId,
    RenderbufferResource,
};

pub use render_targets::{RenderTarget, RenderTargetConfig};

pub use viewport::{ScissorRect, Viewport};

pub use camera::{CameraClearMode, CameraView, MultiCameraRenderer, ViewportLayout};

pub use camera::CameraUniformData;

pub use instancing::{InstanceBufferId, InstanceBufferResource, InstanceData};

pub use compute::{ComputeLimits, ComputeShaderId, ComputeShaderResource, WorkgroupCount};

pub use shadows::{ShadowMap, ShadowMapConfig};

pub use pbr::{PbrMaterialProperties, PbrMaterialTextures, PbrTextureSlot};

pub use models::ModelShading;

pub use ibl::{IblConfig, IblEnvironment};

pub use post_processing::{
    FullscreenTriangle, PingPongTargets, PostProcessEffect, PostProcessPass, PostProcessPipeline,
};

pub use hdr::{HdrConfig, HdrPipeline, ToneMapping};

pub use bloom::{Bloom, BloomConfig};

pub use culling::{CullingStats, FrustumCuller};

pub use render_queue::{
    AutomaticInstancing, GpuDrivenQueue, RenderBatch, RenderBatcher, RenderCommand, RenderPhase,
    RenderQueue, RenderQueueExecutor, RenderQueueStats, RenderSortKey, RenderSortMode,
};

pub use render_graph::{
    CompiledRenderGraph, RenderAccessMode, RenderDependencyGraph, RenderExternalResource,
    RenderExternalResources, RenderGpuExecutor, RenderGpuPassResources, RenderGpuResourcePool,
    RenderGraph, RenderGraphCompiler, RenderGraphError, RenderGraphExecutor, RenderGraphId,
    RenderGraphResult, RenderPass, RenderPassDescriptor, RenderPassId, RenderPassKind,
    RenderPhysicalResource, RenderResource, RenderResourceAccess, RenderResourceAllocation,
    RenderResourceDescriptor, RenderResourceId, RenderResourceInterval, RenderResourceKind,
    RenderResourceLifetime, RenderResourceSize, TransientResourcePool,
};

pub use render_graph::HdrRenderGraph;

pub use resources::{ResourceBudget, ResourceStatistics};

pub use resources::{DeferredDestruction, GpuFenceStatus, ResourceDependencies};

pub use resources::{DeferredResource, GpuSubmissionStatistics};

pub use resources::{ResourceKind, ResourceMetadata, ResourceStatus, ResourceTracker};

pub use resources::{ResourceBudgetError, ResourceHandle, ResourceLeakEntry, ResourceLeakReport};

pub use shared_context::{
    GpuBufferUploadKind, GpuTransferStatistics, GpuUploadBatch, GpuUploadHandle, GpuUploadId,
    GpuUploadQueue, GpuUploadRequest, GpuUploadResult, GpuUploadStatus, GpuUploadTask,
    GpuUploadUsage, GpuUploadWorker, GpuUploadedResourceKind, SharedContextError,
    SharedContextResult,
};

pub use shared_context::GpuUploadedResource;

mod synchronization;
pub use synchronization::{GpuFencePoint, GpuQueue, GpuSemaphore, ResourceBarrier, ResourceState};

pub(crate) mod indirect;
pub use indirect::{
    DispatchIndirectCommand, DrawIndexedIndirectCommand, DrawIndirectCommand, IndirectBuffer,
    IndirectCapabilities, IndirectCommand,
};
