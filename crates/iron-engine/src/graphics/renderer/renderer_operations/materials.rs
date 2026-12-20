use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        materials::{Material, MaterialId},
        renderer::RenderState,
        shaders::{ShaderId, UniformValue},
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn material_shader(&self, id: MaterialId) -> EngineResult<ShaderId> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.shader())
    }

    pub(crate) fn create_material(&mut self, shader: ShaderId) -> EngineResult<MaterialId> {
        if self.shaders.get(shader).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let material = Material::new(shader);

        Ok(self.materials.insert(material))
    }

    pub(crate) fn clone_material(&mut self, id: MaterialId) -> EngineResult<MaterialId> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .clone();

        Ok(self.materials.insert(material))
    }

    pub(crate) fn delete_material(&mut self, id: MaterialId) -> EngineResult<()> {
        self.materials
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(())
    }

    pub(crate) fn set_material_uniform(
        &mut self,
        id: MaterialId,
        name: &str,
        value: UniformValue,
    ) -> EngineResult<()> {
        let shader_id = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .shader();

        let shader = self
            .shaders
            .get_mut(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.validate_uniform_value(&self.gl, name, &value)?;

        let material = self
            .materials
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if material.texture(name).is_some() {
            return Err(EngineError::MaterialParameterConflict {
                name: name.to_owned(),
            });
        }

        material.set_uniform(name, value);

        Ok(())
    }

    pub(crate) fn material_uniform(
        &self,
        id: MaterialId,
        name: &str,
    ) -> EngineResult<Option<UniformValue>> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.uniform(name).copied())
    }

    pub(crate) fn set_material_render_state(
        &mut self,
        id: MaterialId,
        state: RenderState,
    ) -> EngineResult<()> {
        let material = self
            .materials
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        material.set_render_state(state);

        Ok(())
    }

    pub(crate) fn material_render_state(&self, id: MaterialId) -> EngineResult<RenderState> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.render_state())
    }
}
