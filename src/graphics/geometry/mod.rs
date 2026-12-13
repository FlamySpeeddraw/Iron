mod vertex_array;
mod mesh;

pub(crate) use vertex_array::VertexArray;
pub(crate) use mesh::Mesh;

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