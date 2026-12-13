mod debug;
mod renderer;
mod resource;
mod shader;
mod vertex_buffer;
mod vertex_array;
mod render_context;
mod index_buffer;
mod mesh;
mod render_state;
mod uniform;
mod shader_reflection;
mod uniform_array;
mod uniform_buffer;
mod shader_source;
mod capabilities;
mod shader_storage_buffer;
mod material;

pub(crate) use renderer::Renderer;

pub use resource::ResourceId;

pub use render_context::RenderContext;

pub use shader::{
    ShaderId,
    ShaderResource,
};

pub use vertex_buffer::{
    VertexBufferId,
    VertexBufferResource,
    BufferUsage,
};

pub use vertex_array::{
    VertexArrayId,
    VertexArrayResource,
    VertexAttribute,
    VertexLayout,
};

pub use mesh::{
    MeshId,
    MeshResource,
};

pub use render_state::{
    RenderState,
    PolygonMode,
    CullMode,
    FrontFace,
    DepthFunction,
    BlendMode,
};

pub use uniform::UniformValue;

pub use shader_reflection::{
    UniformType,
    UniformInfo,
};

pub use uniform_buffer::{
    UniformBufferId,
    UniformBufferResource,
};

pub use shader_reflection::UniformBlockInfo;

pub use capabilities::{
    GraphicsCapabilities,
    OpenGlVersion,
};

pub use shader_storage_buffer::{
    ShaderStorageBufferId,
    ShaderStorageBufferResource,
};

pub use material::{
    MaterialId,
    MaterialResource,
};