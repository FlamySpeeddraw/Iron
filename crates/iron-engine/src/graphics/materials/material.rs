use std::collections::BTreeMap;

use crate::graphics::{
    renderer::RenderState,
    resources::ResourceId,
    samplers::SamplerId,
    shaders::{ShaderId, UniformValue},
    textures::TextureId,
};

use super::MaterialTexture;

pub enum MaterialResource {}

pub type MaterialId = ResourceId<MaterialResource>;

#[derive(Clone)]
pub(crate) struct Material {
    shader: ShaderId,
    uniforms: BTreeMap<String, UniformValue>,
    textures: BTreeMap<String, MaterialTexture>,
    render_state: RenderState,
}

impl Material {
    pub(crate) fn new(shader: ShaderId) -> Self {
        Self {
            shader,
            uniforms: BTreeMap::new(),
            textures: BTreeMap::new(),
            render_state: RenderState::default(),
        }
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

    pub(crate) fn set_texture(&mut self, name: String, texture: MaterialTexture) {
        self.textures.insert(name, texture);
    }

    pub(crate) fn texture(&self, name: &str) -> Option<&MaterialTexture> {
        self.textures.get(name)
    }

    pub(crate) fn textures(&self) -> &BTreeMap<String, MaterialTexture> {
        &self.textures
    }

    pub(crate) fn remove_texture(&mut self, name: &str) -> Option<MaterialTexture> {
        self.textures.remove(name)
    }

    pub(crate) fn uses_texture(&self, id: TextureId) -> bool {
        self.textures.values().any(|binding| binding.texture == id)
    }

    pub(crate) fn uses_sampler(&self, id: SamplerId) -> bool {
        self.textures
            .values()
            .any(|binding| binding.sampler == Some(id))
    }

    pub(crate) fn render_state(&self) -> RenderState {
        self.render_state
    }

    pub(crate) fn set_render_state(&mut self, state: RenderState) {
        self.render_state = state;
    }
}
