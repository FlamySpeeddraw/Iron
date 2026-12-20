mod model;
mod model_data;
mod model_material_data;
mod model_mesh_data;
mod model_shading;
mod model_vertex;
mod obj_loader;

pub use model::{ModelId, ModelResource};
pub use model_data::ModelData;
pub use model_material_data::ModelMaterialData;
pub use model_mesh_data::ModelMeshData;
pub use model_vertex::ModelVertex;
pub use obj_loader::ObjLoader;

pub(crate) use model::{Model, ModelPart};

pub use model_shading::ModelShading;
