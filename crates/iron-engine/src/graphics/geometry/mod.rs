mod mesh;
mod vertex_array;

pub(crate) use mesh::Mesh;
pub(crate) use vertex_array::VertexArray;

pub use vertex_array::{VertexArrayId, VertexArrayResource, VertexAttribute, VertexLayout};

pub use mesh::{MeshId, MeshResource};
