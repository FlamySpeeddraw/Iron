use super::{CameraComponent, EntityId, LightComponent, ModelComponent, TransformComponent};

#[derive(Debug)]
pub struct Entity {
    id: EntityId,
    name: String,
    enabled: bool,
    parent: Option<EntityId>,
    children: Vec<EntityId>,
    transform: TransformComponent,
    model: Option<ModelComponent>,
    camera: Option<CameraComponent>,
    light: Option<LightComponent>,
    emitter: Option<super::ParticleEmitter>,
}

impl Entity {
    pub(crate) fn new(id: EntityId, name: String) -> Self {
        Self {
            id,
            name,
            enabled: true,
            parent: None,
            children: Vec::new(),
            transform: TransformComponent::default(),
            model: None,
            camera: None,
            light: None,
            emitter: None,
        }
    }

    pub fn id(&self) -> EntityId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn parent(&self) -> Option<EntityId> {
        self.parent
    }

    pub fn children(&self) -> &[EntityId] {
        &self.children
    }

    pub fn transform(&self) -> &TransformComponent {
        &self.transform
    }

    pub fn transform_mut(&mut self) -> &mut TransformComponent {
        &mut self.transform
    }

    pub fn model(&self) -> Option<&ModelComponent> {
        self.model.as_ref()
    }

    pub fn model_mut(&mut self) -> Option<&mut ModelComponent> {
        self.model.as_mut()
    }

    pub fn set_model(&mut self, model: ModelComponent) {
        self.model = Some(model);
    }

    pub fn remove_model(&mut self) -> Option<ModelComponent> {
        self.model.take()
    }

    pub fn camera(&self) -> Option<&CameraComponent> {
        self.camera.as_ref()
    }

    pub fn camera_mut(&mut self) -> Option<&mut CameraComponent> {
        self.camera.as_mut()
    }

    pub fn set_camera(&mut self, camera: CameraComponent) {
        self.camera = Some(camera);
    }

    pub fn remove_camera(&mut self) -> Option<CameraComponent> {
        self.camera.take()
    }

    pub fn particle_emitter(&self) -> Option<&super::ParticleEmitter> {
        self.emitter.as_ref()
    }
    pub fn set_particle_emitter(&mut self, emitter: super::ParticleEmitter) {
        self.emitter = Some(emitter);
    }
    pub fn remove_particle_emitter(&mut self) -> Option<super::ParticleEmitter> {
        self.emitter.take()
    }
    pub fn light(&self) -> Option<&LightComponent> {
        self.light.as_ref()
    }

    pub fn light_mut(&mut self) -> Option<&mut LightComponent> {
        self.light.as_mut()
    }

    pub fn set_light(&mut self, light: LightComponent) {
        self.light = Some(light);
    }

    pub fn remove_light(&mut self) -> Option<LightComponent> {
        self.light.take()
    }

    pub(crate) fn set_parent(&mut self, parent: Option<EntityId>) {
        self.parent = parent;
    }

    pub(crate) fn add_child(&mut self, child: EntityId) {
        if !self.children.contains(&child) {
            self.children.push(child);
        }
    }

    pub(crate) fn remove_child(&mut self, child: EntityId) {
        self.children.retain(|&id| id != child);
    }
}
