use crate::{
    error::EngineResult,
    graphics::shaders::{ShaderId, UniformArray, UniformValue},
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn has_uniform(&mut self, shader: ShaderId, name: &str) -> EngineResult<bool> {
        self.ensure_current();
        self.renderer.has_uniform(shader, name)
    }

    pub fn set_uniform(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: UniformValue,
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.set_uniform(shader, name, value)
    }

    pub fn set_uniform_bool(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: bool,
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Bool(value))
    }

    pub fn set_uniform_int(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: i32,
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Int(value))
    }

    pub fn set_uniform_uint(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: u32,
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::UInt(value))
    }

    pub fn set_uniform_float(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: f32,
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Float(value))
    }

    pub fn set_uniform_vec2(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: [f32; 2],
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Vec2(value))
    }

    pub fn set_uniform_vec3(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: [f32; 3],
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Vec3(value))
    }

    pub fn set_uniform_vec4(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: [f32; 4],
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Vec4(value))
    }

    pub fn set_uniform_mat2(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: [f32; 4],
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Mat2(value))
    }

    pub fn set_uniform_mat3(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: [f32; 9],
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Mat3(value))
    }

    pub fn set_uniform_mat4(
        &mut self,
        shader: ShaderId,
        name: &str,
        value: [f32; 16],
    ) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Mat4(value))
    }

    fn set_uniform_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: UniformArray<'_>,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_uniform_array(shader, name, values)
    }

    pub fn set_uniform_bool_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[bool],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Bool(values))
    }

    pub fn set_uniform_int_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[i32],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Int(values))
    }

    pub fn set_uniform_uint_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[u32],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::UInt(values))
    }

    pub fn set_uniform_float_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[f32],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Float(values))
    }

    pub fn set_uniform_vec2_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[[f32; 2]],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Vec2(values))
    }

    pub fn set_uniform_vec3_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[[f32; 3]],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Vec3(values))
    }

    pub fn set_uniform_vec4_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[[f32; 4]],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Vec4(values))
    }

    pub fn set_uniform_mat2_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[[f32; 4]],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Mat2(values))
    }

    pub fn set_uniform_mat3_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[[f32; 9]],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Mat3(values))
    }

    pub fn set_uniform_mat4_array(
        &mut self,
        shader: ShaderId,
        name: &str,
        values: &[[f32; 16]],
    ) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Mat4(values))
    }
}
