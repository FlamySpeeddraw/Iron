mod shader;
mod shader_reflection;
mod shader_source;
mod uniform;
mod uniform_array;

pub(crate) use shader::Shader;
pub(crate) use uniform_array::UniformArray;

pub use shader::{ShaderId, ShaderResource};

pub use shader_reflection::{UniformBlockInfo, UniformInfo, UniformType};

pub use uniform::UniformValue;
