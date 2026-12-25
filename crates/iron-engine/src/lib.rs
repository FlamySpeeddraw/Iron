#![deny(
    unsafe_op_in_unsafe_fn,
    unnameable_types,
    private_interfaces,
    private_bounds
)]

pub mod animation;
pub use animation::{
    AnimationClip, AnimationLayer, AnimationPlayer, AnimationState, BlendTree, Bone, BoneTrack,
    Interpolation, Keyframe, PlaybackMode, Skeleton, SkeletonPose, TrackChannel,
};

#[cfg(feature = "vulkan")]
pub mod core;
mod error;
#[cfg(feature = "vulkan")]
pub use core::{Engine, VSync, Window, WindowConfig, WindowHandler, WindowId};
pub use error::{EngineError, EngineResult};
#[cfg(feature = "vulkan")]
pub use graphics::RenderContext;
pub mod graphics;
#[cfg(feature = "vulkan")]
pub mod input;
#[cfg(feature = "vulkan")]
pub use input::{ButtonState, CursorMode, InputManager, Key, MouseButton};
#[cfg(feature = "vulkan")]
mod platform;
pub mod profiling;
pub mod threading;
#[cfg(feature = "vulkan")]
pub use graphics::{camera::*, culling::*, tessellation::*};
pub use graphics::{lighting::*, pbr::*, viewport::*};
pub use threading::*;
#[cfg(feature = "vulkan")]
pub mod assets;
#[cfg(feature = "vulkan")]
pub mod scene;
#[cfg(feature = "vulkan")]
pub use assets::*;
#[cfg(feature = "vulkan")]
pub use scene::{
    AnimatedInstances, CASCADE_COUNT, CameraComponent, CascadeConfig, ComponentScene, Decal,
    DecalShape, DrawMode, Entity, EntityId, FogShape, FogVolume, GraphicsQuality, Instance,
    LightComponent, LodChain, LodLevel, LodMetric, MAX_DECALS, MAX_FOG_VOLUMES,
    MAX_PARTICLE_EMITTERS, MAX_PARTICLES, Material, Mesh, ModelComponent, MorphDelta, MorphTarget,
    ParticleEmitter, QualityFallback, QualitySelection, SHADOW_RESOLUTION, Scene,
    ScenePreparationStats, SceneRenderer, SceneThreading, SceneThreadingConfig, ShadowCascade,
    SkeletonInstance, SpatialIndex, SpatialObject, SpatialPartition, SpatialStats, Terrain,
    TransformComponent, Vertex, VertexWeights, shadow_cascades,
};

pub use backend::{
    CommandBuffer, CommandReport, DebugLabel, GraphicsApi, GraphicsBackend, GraphicsCapabilities,
    GraphicsResourceBackend, RendererBackend, SampledFormat, SampledTexture, SceneTargetSupport,
};
pub use graphics::backend;
pub use graphics::geometry::{
    CompressedGeometry, Geometry, HeightMap, MeshBuilder, MeshStatistics, Meshlet, Meshlets,
    SurfaceVertex, TerrainChunk,
};
pub use graphics::shaders::*;
pub use graphics::{DebugDraw, DebugLine, PerformanceOverlay, ResourceBudget};
pub use graphics::{
    DeviceResource, GpuSubmissionStatistics, GraphicsDevice, ResourceBarrier, ResourceInventory,
    ResourceState, ResourceStatistics, ResourceStatus, TextureFormat, render_graph::*,
};
pub use iron_math as math;
pub use iron_math::{Aabb, BoundingSphere, Frustum, Intersection, Plane};
pub use iron_math::{Matrix3, Matrix4, Quaternion, Transform, Vector2, Vector3, Vector4};
pub use profiling::*;

pub use graphics::{
    ResourceId, ShaderStorageBufferId, ShaderStorageBufferResource, TextureId, TextureResource,
};
