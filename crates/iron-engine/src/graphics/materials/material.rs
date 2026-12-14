use std::collections::BTreeMap;

use crate::graphics::{
    resources::ResourceId,
    renderer::RenderState,

    shaders::{
        ShaderId,
        UniformValue,
    },
};


pub enum MaterialResource {}


pub type MaterialId = ResourceId<MaterialResource>;


#[derive(Debug, Clone)]
pub(crate) struct Material {
    shader: ShaderId,
    uniforms: BTreeMap<String, UniformValue>,
    render_state: RenderState
}


impl Material {
    pub(crate) fn new(shader: ShaderId) -> Self {
        Self { shader, uniforms: BTreeMap::new(), render_state: RenderState::default() }
    }


    pub(crate) fn shader(&self) -> ShaderId {
        self.shader
    }


    pub(crate) fn set_uniform(&mut self, name: &str, value: UniformValue) {
        self.uniforms.insert(name.to_owned(), value);
    }


    pub(crate) fn uniform(&self, name: &str) -> Option<&UniformValue> {
        self.uniforms.get(name)
    }


    pub(crate) fn uniforms(&self) -> &BTreeMap<String, UniformValue> {
        &self.uniforms
    }


    pub(crate) fn render_state(&self) -> RenderState {
        self.render_state
    }


    pub(crate) fn set_render_state(&mut self, state: RenderState) {
        self.render_state = state;
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    use crate::graphics::{
        resources::{
            RendererId,
            ResourceStorage,
        },

        shaders::ShaderResource,

        renderer::PolygonMode,
    };


    fn material() -> Material { 
        let owner = RendererId::new();

        let mut shaders = ResourceStorage::<(), ShaderResource>::new(owner);

        let shader = shaders.insert(());

        Material::new(shader)
    }


    #[test]
    fn material_has_default_render_state() {
        let material = material();

        assert_eq!(material.render_state(), RenderState::default());
    }


    #[test]
    fn material_has_no_uniforms_by_default() {
        let material = material();

        assert!(material.uniforms().is_empty());
    }


    #[test]
    fn set_uniform_value() {
        let mut material = material();

        material.set_uniform("uScale", UniformValue::Float(0.5));

        assert_eq!(material.uniform("uScale"), Some(&UniformValue::Float(0.5)));
    }


    #[test]
    fn replace_uniform_value() {
        let mut material = material();

        material.set_uniform("uScale", UniformValue::Float(0.5));
        material.set_uniform("uScale", UniformValue::Float(1.0));

        assert_eq!(material.uniform("uScale"), Some(&UniformValue::Float(1.0)));
        assert_eq!(material.uniforms().len(), 1);
    }


    #[test]
    fn missing_uniform() {
        let material = material();

        assert!(material.uniform("uUnknown").is_none());
    }


    #[test]
    fn cloned_material_preserves_shader() {
        let original = material();
        let cloned = original.clone();

        assert_eq!(original.shader(), cloned.shader());
    }


    #[test]
    fn cloned_material_has_independent_uniforms() {
        let mut original = material();

        original.set_uniform("uScale", UniformValue::Float(0.5));

        let mut cloned = original.clone();

        cloned.set_uniform("uScale", UniformValue::Float(1.0));

        assert_eq!(original.uniform("uScale"), Some(&UniformValue::Float(0.5)));
        assert_eq!(cloned.uniform("uScale"), Some(&UniformValue::Float(1.0)));
    }


    #[test]
    fn cloned_material_has_independent_render_state() {
        let original = material();
        let mut cloned = original.clone();

        cloned.set_render_state(RenderState { polygon_mode: PolygonMode::Line, ..Default::default() });

        assert_eq!(original.render_state().polygon_mode, PolygonMode::Fill);
        assert_eq!(cloned.render_state().polygon_mode, PolygonMode::Line);
    }
}
