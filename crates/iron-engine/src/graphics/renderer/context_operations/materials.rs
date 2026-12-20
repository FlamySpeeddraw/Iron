use crate::{
    error::EngineResult,
    graphics::{
        materials::MaterialId,
        renderer::RenderState,
        shaders::{ShaderId, UniformValue},
    },
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn material_shader(&self, id: MaterialId) -> EngineResult<ShaderId> {
        self.renderer.material_shader(id)
    }

    pub fn create_material(&mut self, shader: ShaderId) -> EngineResult<MaterialId> {
        self.renderer.create_material(shader)
    }

    pub fn clone_material(&mut self, id: MaterialId) -> EngineResult<MaterialId> {
        self.renderer.clone_material(id)
    }

    pub fn delete_material(&mut self, id: MaterialId) -> EngineResult<()> {
        self.renderer.delete_material(id)
    }

    pub fn material_uniform(
        &self,
        id: MaterialId,
        name: &str,
    ) -> EngineResult<Option<UniformValue>> {
        self.renderer.material_uniform(id, name)
    }

    pub fn set_material_uniform(
        &mut self,
        id: MaterialId,
        name: &str,
        value: UniformValue,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.set_material_uniform(id, name, value)
    }

    pub fn set_material_bool(
        &mut self,
        id: MaterialId,
        name: &str,
        value: bool,
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Bool(value))
    }

    pub fn set_material_int(&mut self, id: MaterialId, name: &str, value: i32) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Int(value))
    }

    pub fn set_material_uint(
        &mut self,
        id: MaterialId,
        name: &str,
        value: u32,
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::UInt(value))
    }

    pub fn set_material_float(
        &mut self,
        id: MaterialId,
        name: &str,
        value: f32,
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Float(value))
    }

    pub fn set_material_vec2(
        &mut self,
        id: MaterialId,
        name: &str,
        value: [f32; 2],
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Vec2(value))
    }

    pub fn set_material_vec3(
        &mut self,
        id: MaterialId,
        name: &str,
        value: [f32; 3],
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Vec3(value))
    }

    pub fn set_material_vec4(
        &mut self,
        id: MaterialId,
        name: &str,
        value: [f32; 4],
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Vec4(value))
    }

    pub fn set_material_mat2(
        &mut self,
        id: MaterialId,
        name: &str,
        value: [f32; 4],
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Mat2(value))
    }

    pub fn set_material_mat3(
        &mut self,
        id: MaterialId,
        name: &str,
        value: [f32; 9],
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Mat3(value))
    }

    pub fn set_material_mat4(
        &mut self,
        id: MaterialId,
        name: &str,
        value: [f32; 16],
    ) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Mat4(value))
    }

    pub fn material_render_state(&self, id: MaterialId) -> EngineResult<RenderState> {
        self.renderer.material_render_state(id)
    }

    pub fn set_material_render_state(
        &mut self,
        id: MaterialId,
        state: RenderState,
    ) -> EngineResult<()> {
        self.renderer.set_material_render_state(id, state)
    }

    pub fn apply_material(&mut self, id: MaterialId) -> EngineResult<ShaderId> {
        self.ensure_current();
        self.renderer.apply_material(id)
    }
}
