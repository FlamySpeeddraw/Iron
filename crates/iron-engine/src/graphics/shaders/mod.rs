mod shader;
mod shader_source;
mod shader_reflection;
mod uniform;
mod uniform_array;

pub(crate) use shader::Shader;
pub(crate) use uniform_array::UniformArray;

pub use shader::{
    ShaderId,
    ShaderResource,
};

pub use shader_reflection::{
    UniformType,
    UniformInfo,
    UniformBlockInfo,
};

pub use uniform::UniformValue;