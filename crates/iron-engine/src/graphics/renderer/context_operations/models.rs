use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::{
    EngineError, EngineResult,
    graphics::{
        geometry::MeshId,
        materials::MaterialId,
        models::{Model, ModelData, ModelId, ModelMaterialData, ModelPart, ModelVertex},
        renderer::{CullMode, RenderState},
        samplers::{SamplerConfig, SamplerId},
        shaders::ShaderId,
        textures::{TextureConfig, TextureFormat, TextureId},
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn load_model(
        &mut self,
        path: impl AsRef<Path>,
        shader: ShaderId,
    ) -> EngineResult<ModelId> {
        let data = ModelData::load_obj(path)?;

        self.create_model(&data, shader)
    }

    pub fn create_model(&mut self, data: &ModelData, shader: ShaderId) -> EngineResult<ModelId> {
        if !data.is_valid() {
            return Err(EngineError::InvalidModelData);
        }

        self.ensure_current();

        let mut model = Model::new(shader);

        match self.upload_model(data, &mut model) {
            Ok(()) => Ok(self.renderer.insert_model(model)),

            Err(error) => {
                if let Err(cleanup_error) = self.renderer.destroy_model_resources(model) {
                    eprintln!("Model cleanup failed: {cleanup_error}");
                }

                Err(error)
            }
        }
    }

    fn upload_model(&mut self, data: &ModelData, model: &mut Model) -> EngineResult<()> {
        let sampler = self.create_sampler(SamplerConfig::linear_mipmap())?;

        model.sampler = Some(sampler);

        let mut texture_cache = HashMap::<PathBuf, TextureId>::new();

        let mut white_texture = None;

        let mut material_cache = HashMap::<Option<usize>, MaterialId>::new();

        let default_material = ModelMaterialData::default();

        let layout = ModelVertex::layout();

        for mesh_data in &data.meshes {
            let material = match material_cache.get(&mesh_data.material_index).copied() {
                Some(material) => material,

                None => {
                    let material_data = match mesh_data.material_index {
                        Some(index) => &data.materials[index],

                        None => &default_material,
                    };

                    let texture = self.upload_model_texture(
                        material_data,
                        model,
                        &mut texture_cache,
                        &mut white_texture,
                    )?;

                    let material =
                        self.upload_model_material(material_data, model, texture, sampler)?;

                    material_cache.insert(mesh_data.material_index, material);

                    material
                }
            };

            let vertices = mesh_data.vertex_data();

            let mesh: MeshId = self.create_mesh(&vertices, &mesh_data.indices, &layout)?;

            model.meshes.push(mesh);

            model.parts.push(ModelPart { mesh, material });
        }

        Ok(())
    }

    fn upload_model_texture(
        &mut self,
        data: &ModelMaterialData,
        model: &mut Model,
        cache: &mut HashMap<PathBuf, TextureId>,
        white_texture: &mut Option<TextureId>,
    ) -> EngineResult<TextureId> {
        if let Some(path) = &data.diffuse_texture {
            let key = path.canonicalize().unwrap_or_else(|_| path.clone());

            if let Some(&texture) = cache.get(&key) {
                return Ok(texture);
            }

            let texture = self.create_texture_2d_from_file(
                path,
                TextureFormat::Rgba8,
                TextureConfig::default(),
            )?;

            model.textures.push(texture);

            cache.insert(key, texture);

            return Ok(texture);
        }

        if let Some(texture) = *white_texture {
            return Ok(texture);
        }

        let texture = self.create_texture_2d(
            1,
            1,
            TextureFormat::Rgba8,
            &[255, 255, 255, 255],
            TextureConfig::default(),
        )?;

        model.textures.push(texture);

        *white_texture = Some(texture);

        Ok(texture)
    }

    fn upload_model_material(
        &mut self,
        data: &ModelMaterialData,
        model: &mut Model,
        texture: TextureId,
        sampler: SamplerId,
    ) -> EngineResult<MaterialId> {
        let material = self.create_material(model.shader)?;

        model.materials.push(material);

        self.set_material_render_state(
            material,
            RenderState {
                cull_mode: CullMode::Back,
                depth_test: true,
                depth_write: true,
                ..RenderState::default()
            },
        )?;

        self.set_material_texture(material, "uAlbedo", texture, Some(sampler), 0)?;

        self.set_material_vec4(
            material,
            "uTint",
            [
                data.diffuse_color.x,
                data.diffuse_color.y,
                data.diffuse_color.z,
                data.opacity,
            ],
        )?;

        self.set_material_vec2(material, "uTiling", [1.0, 1.0])?;

        self.set_material_vec3(material, "uSpecularColor", data.specular_color.to_array())?;

        self.set_material_float(material, "uShininess", data.shininess.max(1.0))?;

        Ok(material)
    }

    pub fn model_shader(&self, id: ModelId) -> EngineResult<ShaderId> {
        self.renderer.model_shader(id)
    }

    pub fn model_mesh_count(&self, id: ModelId) -> EngineResult<usize> {
        self.renderer.model_mesh_count(id)
    }

    pub fn model_material_count(&self, id: ModelId) -> EngineResult<usize> {
        self.renderer.model_material_count(id)
    }

    pub fn model_texture_count(&self, id: ModelId) -> EngineResult<usize> {
        self.renderer.model_texture_count(id)
    }

    pub fn draw_model(&mut self, id: ModelId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.draw_model(id)
    }

    pub fn draw_model_with_shader(&mut self, id: ModelId, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.draw_model_with_shader(id, shader)
    }

    pub fn delete_model(&mut self, id: ModelId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_model(id)
    }
}
