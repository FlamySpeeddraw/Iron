#![deny(unsafe_op_in_unsafe_fn)]

pub mod assets;
pub mod core;
pub mod graphics;
pub mod input;
pub mod profiling;
pub mod scene;
pub mod threading;

mod error;

pub use core::{Engine, VSync, Window, WindowConfig, WindowHandler, WindowId};

pub use error::{EngineError, EngineResult};

pub use graphics::{
    BlendMode, CullMode, DepthFunction, FrontFace, GraphicsCapabilities, GraphicsDevice,
    OpenGlVersion, PolygonMode, RenderContext, RenderState,
};

pub use graphics::ResourceId;
pub use graphics::{
    AllocationStrategy, GpuAllocationId, GpuAllocationInfo, GpuHeapDescriptor, GpuHeapId,
    GpuHeapKind, GpuHeapStatistics, GpuMemoryType,
};
pub use graphics::{PipelineCacheStatistics, PipelineDescriptor, PipelineId};

pub use graphics::{BufferUsage, ShaderStorageBufferId, UniformBufferId, VertexBufferId};

pub use graphics::{MeshId, VertexArrayId, VertexAttribute, VertexLayout};

pub use graphics::{
    ShaderCacheStatistics, ShaderId, ShaderLanguage, ShaderPermutations, ShaderVariant,
    UniformBlockInfo, UniformInfo, UniformType, UniformValue,
};

pub use graphics::MaterialId;

pub use iron_math as math;
pub use iron_math::{Matrix3, Matrix4, Quaternion, Transform, Vector2, Vector3, Vector4};

pub use input::{ButtonState, CursorMode, InputManager, Key, MouseButton};

pub use graphics::{
    Camera, CameraController, FpsCameraBindings, FpsCameraConfig, FpsCameraController, Projection,
};

pub use graphics::{
    TextureConfig, TextureFormat, TextureId, TextureMagFilter, TextureMinFilter, TextureWrap,
};

pub use graphics::{SamplerConfig, SamplerId};

pub use graphics::MaterialTexture;

pub use graphics::{DirectionalLight, LightAttenuation, PointLight, SpotLight};

pub use graphics::{ModelData, ModelId, ModelMaterialData, ModelMeshData, ModelVertex, ObjLoader};

pub use assets::AssetStatistics;

pub use scene::{
    CameraComponent, Entity, EntityId, LightComponent, ModelComponent, Scene, SceneRenderer,
    TransformComponent,
};

pub use graphics::{CubemapFace, CubemapId};

pub use graphics::Skybox;

pub use graphics::{FramebufferConfig, FramebufferId, RenderbufferFormat, RenderbufferId};

pub use graphics::{RenderTarget, RenderTargetConfig};

pub use graphics::{ScissorRect, Viewport};

pub use graphics::{CameraClearMode, CameraView, MultiCameraRenderer, ViewportLayout};

pub use graphics::CameraUniformData;

pub use graphics::{InstanceBufferId, InstanceData};

pub use graphics::{ComputeLimits, ComputeShaderId, WorkgroupCount};

pub use graphics::{ShadowMap, ShadowMapConfig};

pub use graphics::{PbrMaterialProperties, PbrMaterialTextures, PbrTextureSlot};

pub use graphics::ModelShading;

pub use graphics::{IblConfig, IblEnvironment};

pub use graphics::{
    FullscreenTriangle, PingPongTargets, PostProcessEffect, PostProcessPass, PostProcessPipeline,
};

pub use graphics::{HdrConfig, HdrPipeline, ToneMapping};

pub use graphics::{Bloom, BloomConfig};

pub use graphics::culling::{CullingStats, FrustumCuller};

pub use iron_math::{Aabb, BoundingSphere, Frustum, Intersection, Plane};

pub use graphics::render_queue::{
    AutomaticInstancing, GpuDrivenQueue, RenderBatch, RenderBatcher, RenderCommand, RenderPhase,
    RenderQueue, RenderQueueExecutor, RenderQueueStats, RenderSortKey, RenderSortMode,
};

pub use graphics::render_graph::{
    CompiledRenderGraph, RenderAccessMode, RenderDependencyGraph, RenderExternalResource,
    RenderExternalResources, RenderGpuExecutor, RenderGpuPassResources, RenderGpuResourcePool,
    RenderGraph, RenderGraphCompiler, RenderGraphError, RenderGraphExecutor, RenderGraphId,
    RenderGraphResult, RenderPass, RenderPassDescriptor, RenderPassId, RenderPassKind,
    RenderPhysicalResource, RenderResource, RenderResourceAccess, RenderResourceAllocation,
    RenderResourceDescriptor, RenderResourceId, RenderResourceInterval, RenderResourceKind,
    RenderResourceLifetime, RenderResourceSize, TransientResourcePool,
};

pub use scene::SceneRenderGraph;

pub use graphics::bloom::GraphBloom;
pub use graphics::hdr::GraphToneMapping;

pub use graphics::render_graph::HdrRenderGraph;

pub use graphics::{ResourceBudget, ResourceStatistics};

pub use graphics::{DeferredDestruction, GpuFenceStatus, ResourceDependencies};

pub use graphics::{DeferredResource, GpuSubmissionStatistics};

pub use graphics::{ResourceKind, ResourceMetadata, ResourceStatus, ResourceTracker};

pub use graphics::{ResourceBudgetError, ResourceHandle, ResourceLeakEntry, ResourceLeakReport};

pub use threading::{
    JobHandle, JobSystem, Parallel, ParallelCulling, ParallelCullingResult,
    ParallelCullingStatistics, ParallelRenderQueue, TaskScheduler, ThreadPool, ThreadPoolError,
    ThreadPoolResult,
};

pub use scene::{SceneThreading, SceneThreadingConfig};

pub use graphics::{
    GpuBufferUploadKind, GpuTransferStatistics, GpuUploadBatch, GpuUploadHandle, GpuUploadId,
    GpuUploadQueue, GpuUploadRequest, GpuUploadResult, GpuUploadStatus, GpuUploadTask,
    GpuUploadUsage, GpuUploadWorker, GpuUploadedResourceKind, SharedContextError,
    SharedContextResult,
};

pub use graphics::GpuUploadedResource;

pub use profiling::{
    CpuProfiler, DrawStatistics, FrameSample, FrameStatistics, GpuProfiler, GpuProfilerConfig,
    GpuProfilerStatistics, GpuSample, GpuTimerId, PerformanceHistory, PerformanceSnapshot,
    ProfileSample, ProfileScope, ProfileStatistics, ProfilerConfig, ResourcePerformanceMetrics,
};

pub use graphics::{GpuFencePoint, GpuQueue, GpuSemaphore, ResourceBarrier, ResourceState};

pub use graphics::{
    DispatchIndirectCommand, DrawIndexedIndirectCommand, DrawIndirectCommand, IndirectBuffer,
    IndirectCapabilities, IndirectCommand,
};
