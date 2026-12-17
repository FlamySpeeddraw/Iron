use std::path::Path;

use crate::{EngineError, EngineResult, Vector2, Vector3};

use super::{ModelData, ModelMaterialData, ModelMeshData, ModelVertex};

pub struct ObjLoader;

impl ObjLoader {
    pub fn load(path: impl AsRef<Path>) -> EngineResult<ModelData> {
        let path = path.as_ref();

        let options = tobj::LoadOptions {
            triangulate: true,
            single_index: true,
            ignore_points: true,
            ignore_lines: true,
            ..Default::default()
        };

        let (models, materials) =
            tobj::load_obj(path, &options).map_err(|source| EngineError::ModelLoad {
                path: path.to_path_buf(),
                source,
            })?;

        let materials = materials.map_err(|source| EngineError::ModelLoad {
            path: path.to_path_buf(),
            source,
        })?;

        let directory = path.parent().unwrap_or_else(|| Path::new("."));

        let materials = materials
            .into_iter()
            .map(|material| Self::convert_material(material, directory))
            .collect();

        let meshes = models
            .into_iter()
            .map(Self::convert_mesh)
            .collect::<EngineResult<Vec<_>>>()?;

        let data = ModelData {
            source: path.to_path_buf(),
            meshes,
            materials,
        };

        if !data.is_valid() {
            return Err(EngineError::InvalidModelData);
        }

        Ok(data)
    }

    fn convert_material(material: tobj::Material, directory: &Path) -> ModelMaterialData {
        let diffuse_color = material
            .diffuse
            .map(Vector3::from_array)
            .unwrap_or(Vector3::ONE);

        let specular_color = material
            .specular
            .map(Vector3::from_array)
            .unwrap_or(Vector3::splat(0.5));

        let diffuse_texture = material
            .diffuse_texture
            .filter(|path| !path.trim().is_empty())
            .map(|path| directory.join(path));

        ModelMaterialData {
            name: material.name,
            diffuse_color,
            specular_color,
            shininess: material.shininess.unwrap_or(32.0),
            opacity: material.dissolve.unwrap_or(1.0),
            diffuse_texture,
        }
    }

    fn convert_mesh(model: tobj::Model) -> EngineResult<ModelMeshData> {
        let mesh = model.mesh;

        if mesh.positions.is_empty() || mesh.positions.len() % 3 != 0 {
            return Err(EngineError::InvalidModelData);
        }

        let vertex_count = mesh.positions.len() / 3;

        let has_normals = !mesh.normals.is_empty();
        let has_tex_coords = !mesh.texcoords.is_empty();

        if has_normals && mesh.normals.len() != vertex_count * 3 {
            return Err(EngineError::InvalidModelData);
        }

        if has_tex_coords && mesh.texcoords.len() != vertex_count * 2 {
            return Err(EngineError::InvalidModelData);
        }

        let mut vertices = Vec::with_capacity(vertex_count);

        let mut generate_normals = !has_normals;

        for index in 0..vertex_count {
            let position = Vector3::new(
                mesh.positions[index * 3],
                mesh.positions[index * 3 + 1],
                mesh.positions[index * 3 + 2],
            );

            let normal = if has_normals {
                let normal = Vector3::new(
                    mesh.normals[index * 3],
                    mesh.normals[index * 3 + 1],
                    mesh.normals[index * 3 + 2],
                );

                if !normal.is_finite() {
                    return Err(EngineError::InvalidModelData);
                }

                match normal.try_normalized() {
                    Some(normal) => normal,
                    None => {
                        generate_normals = true;
                        Vector3::ZERO
                    }
                }
            } else {
                Vector3::ZERO
            };

            let tex_coord = if has_tex_coords {
                Vector2::new(mesh.texcoords[index * 2], mesh.texcoords[index * 2 + 1])
            } else {
                Vector2::ZERO
            };

            vertices.push(ModelVertex::new(position, normal, tex_coord));
        }

        let mut data = ModelMeshData {
            name: model.name,
            vertices,
            indices: mesh.indices,
            material_index: mesh.material_id,
        };

        if !data.is_valid() {
            return Err(EngineError::InvalidModelData);
        }

        if generate_normals && !data.generate_normals() {
            return Err(EngineError::InvalidModelData);
        }

        Ok(data)
    }
}
