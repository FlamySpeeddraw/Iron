#![deny(unsafe_op_in_unsafe_fn)]

pub mod core;
pub mod graphics;

mod error;

pub use core::{
    Engine,
    Window,
    WindowConfig,
    WindowId,
    WindowHandler,
    VSync,
};

pub use error::{
    EngineError,
    EngineResult,
};

pub use graphics::{
    RenderContext,
    RenderState,

    PolygonMode,
    CullMode,
    FrontFace,
    DepthFunction,
    BlendMode,

    GraphicsCapabilities,
    OpenGlVersion,
};

pub use graphics::ResourceId;

pub use graphics::{
    BufferUsage,
    VertexBufferId,
    UniformBufferId,
    ShaderStorageBufferId,
};

pub use graphics::{
    VertexArrayId,
    VertexAttribute,
    VertexLayout,
    MeshId,
};

pub use graphics::{
    ShaderId,
    UniformValue,
    UniformType,
    UniformInfo,
    UniformBlockInfo,
};

pub use graphics::MaterialId;

pub use iron_math as math;
pub use iron_math::Vector2;