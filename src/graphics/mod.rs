pub mod renderer;
pub mod resources;
pub mod buffers;
pub mod geometry;
pub mod shaders;
pub mod materials;

pub(crate) use renderer::Renderer;

pub use renderer::{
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

pub use resources::ResourceId;

pub use buffers::{
    BufferUsage,

    VertexBufferId,
    VertexBufferResource,

    UniformBufferId,
    UniformBufferResource,

    ShaderStorageBufferId,
    ShaderStorageBufferResource,
};

pub use geometry::{
    VertexArrayId,
    VertexArrayResource,

    VertexAttribute,
    VertexLayout,

    MeshId,
    MeshResource,
};

pub use shaders::{
    ShaderId,
    ShaderResource,

    UniformValue,
    UniformType,
    UniformInfo,
    UniformBlockInfo,
};

pub use materials::{
    MaterialId,
    MaterialResource,
};
