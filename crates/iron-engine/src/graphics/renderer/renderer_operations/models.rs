use crate::{
    EngineError, EngineResult, MaterialId,
    graphics::{
        models::{Model, ModelId},
        shaders::ShaderId,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn insert_model(&mut self, model: Model) -> ModelId {
        self.models.insert(model)
    }

    pub(crate) fn model_bounds(&self, id: ModelId) -> EngineResult<iron_math::Aabb> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(model.bounds)
    }

    pub(crate) fn set_model_bounds(
        &mut self,
        id: ModelId,
        bounds: iron_math::Aabb,
    ) -> EngineResult<()> {
        let model = self
            .models
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        model.bounds = bounds;

        Ok(())
    }

    pub(crate) fn model_shader(&self, id: ModelId) -> EngineResult<ShaderId> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(model.shader)
    }

    pub(crate) fn model_mesh_count(&self, id: ModelId) -> EngineResult<usize> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(model.mesh_count())
    }

    pub(crate) fn model_material_count(&self, id: ModelId) -> EngineResult<usize> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(model.material_count())
    }

    pub(crate) fn model_material(&self, id: ModelId, index: usize) -> EngineResult<MaterialId> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        model
            .materials
            .get(index)
            .copied()
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn model_texture_count(&self, id: ModelId) -> EngineResult<usize> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(model.texture_count())
    }

    pub(crate) fn draw_model(&mut self, id: ModelId) -> EngineResult<()> {
        let part_count = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .parts
            .len();

        for index in 0..part_count {
            let part = self
                .models
                .get(id)
                .ok_or(EngineError::InvalidGraphicsResource)?
                .parts[index];

            self.draw_mesh_with_material(part.mesh, part.material)?;
        }

        Ok(())
    }

    pub(crate) fn draw_model_with_shader(
        &mut self,
        id: ModelId,
        shader: ShaderId,
    ) -> EngineResult<()> {
        let part_count = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .parts
            .len();

        for index in 0..part_count {
            let mesh = self
                .models
                .get(id)
                .ok_or(EngineError::InvalidGraphicsResource)?
                .parts[index]
                .mesh;

            self.draw_mesh(mesh, shader)?;
        }

        Ok(())
    }

    pub(crate) fn destroy_model_resources(&mut self, model: Model) -> EngineResult<()> {
        let mut first_error = None;

        for material in model.materials {
            if let Err(error) = self.delete_material(material) {
                first_error.get_or_insert(error);
            }
        }

        for mesh in model.meshes {
            if let Err(error) = self.delete_mesh(mesh) {
                first_error.get_or_insert(error);
            }
        }

        for texture in model.textures {
            if let Err(error) = self.delete_texture(texture) {
                first_error.get_or_insert(error);
            }
        }

        if let Some(sampler) = model.sampler
            && let Err(error) = self.delete_sampler(sampler)
        {
            first_error.get_or_insert(error);
        }

        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    pub(in super::super) fn destroy_model(&mut self, id: ModelId) -> EngineResult<()> {
        let model = self
            .models
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        self.destroy_model_resources(model)
    }

    pub(crate) fn delete_model(&mut self, id: ModelId) -> EngineResult<()> {
        if self.assets.models.contains(id) {
            return Err(EngineError::AssetManagedResource);
        }

        self.destroy_model(id)
    }

    pub(crate) fn model_part(
        &self,
        id: crate::ModelId,
        index: usize,
    ) -> EngineResult<(crate::MeshId, crate::MaterialId)> {
        let model = self
            .models
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let part = model
            .parts
            .get(index)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok((part.mesh, part.material))
    }
}
