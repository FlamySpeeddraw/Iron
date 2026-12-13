mod engine;
mod window;
mod window_handler;
mod error;

pub mod graphics;

pub use engine::Engine;

pub use window::{
    Window,
    WindowId,
    WindowConfig,
    VSync,
};

pub use window_handler::WindowHandler;

pub use error::{
    EngineError,
    EngineResult,
};

pub use graphics::{
    RenderContext,
    ResourceId,
    ShaderId,
    VertexBufferId,
    VertexArrayId,
    VertexAttribute,
    VertexLayout,
    BufferUsage,
    MeshId,

    RenderState,
    PolygonMode,
    CullMode,
    FrontFace,
    DepthFunction,
    BlendMode,

    UniformValue,

    UniformType,
    UniformInfo,

    UniformBufferId,
    UniformBlockInfo,

    GraphicsCapabilities,
    OpenGlVersion,
    ShaderStorageBufferId,

    MaterialId
};