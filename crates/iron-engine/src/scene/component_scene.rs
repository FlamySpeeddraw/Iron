use super::{Entity, EntityId, ModelComponent, Scene, entity_id::SceneId};
use crate::{EngineError, EngineResult, Matrix4, Quaternion, Transform};
use std::collections::BTreeMap;

pub struct ComponentScene {
    id: SceneId,
    next: u64,
    entities: BTreeMap<u64, Entity>,
    camera: Option<EntityId>,
    stack: Vec<super::scene_threading::Node>,
    parallel_transforms: usize,
    pub scene: Scene,
    pub(super) model_ids: Vec<EntityId>,
    pub(super) models: Vec<(ModelComponent, Matrix4)>,
    pub(super) view: Option<crate::Camera>,
    pub(super) emitters: Vec<super::particles::PackedEmitter>,
    pub(super) lights: Vec<super::LightComponent>,
}

impl Default for ComponentScene {
    fn default() -> Self {
        Self::new()
    }
}
impl ComponentScene {
    pub fn new() -> Self {
        Self {
            id: SceneId::new(),
            next: 0,
            entities: BTreeMap::new(),
            camera: None,
            stack: Vec::new(),
            parallel_transforms: 0,
            scene: Scene::default(),
            model_ids: Vec::new(),
            models: Vec::new(),
            view: None,
            emitters: Vec::new(),
            lights: Vec::new(),
        }
    }
    pub fn create_entity(&mut self, name: impl Into<String>) -> EntityId {
        let id = EntityId::new(self.id, self.next);
        self.next = self
            .next
            .checked_add(1)
            .expect("Entity identifier overflow");
        self.entities
            .insert(id.index(), Entity::new(id, name.into()));
        id
    }
    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        if !id.belongs_to(self.id) {
            return None;
        }
        self.entities.get(&id.index())
    }
    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        if !id.belongs_to(self.id) {
            return None;
        }
        self.entities.get_mut(&id.index())
    }
    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }
    pub fn find_entity(&self, name: &str) -> Option<EntityId> {
        self.entities().find(|e| e.name() == name).map(Entity::id)
    }
    fn require(&self, id: EntityId) -> EngineResult<&Entity> {
        self.entity(id)
            .ok_or_else(|| EngineError("Unknown scene entity".into()))
    }
    pub fn set_transform(&mut self, id: EntityId, transform: Transform) -> EngineResult<()> {
        self.entity_mut(id)
            .ok_or_else(|| EngineError("Unknown scene entity".into()))?
            .transform_mut()
            .set_local(transform);
        Ok(())
    }
    pub fn set_active_camera(&mut self, id: EntityId) -> EngineResult<()> {
        if self.require(id)?.camera().is_none() {
            return Err(EngineError("Missing camera component".into()));
        }
        self.camera = Some(id);
        Ok(())
    }
    pub fn active_camera(&self) -> Option<EntityId> {
        self.camera
    }
    pub fn clear_active_camera(&mut self) {
        self.camera = None;
    }
    pub fn set_parent(&mut self, child: EntityId, parent: Option<EntityId>) -> EngineResult<()> {
        let old = self.require(child)?.parent();
        if old == parent {
            return Ok(());
        }
        let mut ancestor = parent;
        while let Some(id) = ancestor {
            if id == child {
                return Err(EngineError("Scene hierarchy cycle".into()));
            }
            ancestor = self.require(id)?.parent();
        }
        if let Some(id) = old {
            self.entity_mut(id).unwrap().remove_child(child);
        }
        if let Some(id) = parent {
            self.entity_mut(id).unwrap().add_child(child);
        }
        self.entity_mut(child).unwrap().set_parent(parent);
        Ok(())
    }
    pub fn destroy_entity(&mut self, id: EntityId) -> EngineResult<()> {
        self.set_parent(id, None)?;
        let mut pending = vec![id];
        while let Some(current) = pending.pop() {
            let entity = self.entities.remove(&current.index()).unwrap();
            pending.extend_from_slice(entity.children());
            if self.camera == Some(current) {
                self.camera = None;
            }
        }
        Ok(())
    }
    pub fn update_world_transforms(&mut self) -> EngineResult<()> {
        self.update_transforms(None)
    }
    pub fn update_world_transforms_parallel(
        &mut self,
        threading: &super::SceneThreading,
    ) -> EngineResult<()> {
        self.update_transforms(Some(threading))
    }
    pub fn parallel_transform_count(&self) -> usize {
        self.parallel_transforms
    }
    pub(super) fn update_transforms(
        &mut self,
        threading: Option<&super::SceneThreading>,
    ) -> EngineResult<()> {
        self.parallel_transforms = 0;
        self.stack.clear();
        self.models.clear();
        self.model_ids.clear();
        self.view = None;
        self.lights.clear();
        self.emitters.clear();
        self.stack.extend(
            self.entities
                .values()
                .rev()
                .filter(|e| e.parent().is_none())
                .map(|e| (e.id(), Matrix4::IDENTITY, Quaternion::IDENTITY, true)),
        );
        self.parallel_transforms +=
            super::scene_threading::resolve_siblings(&mut self.stack, &self.entities, threading)?;
        while let Some((id, world, rotation, enabled)) = self.stack.pop() {
            let e = self.entities.get_mut(&id.index()).unwrap();
            e.transform_mut().set_world_matrix(world);
            let enabled = enabled && e.is_enabled();
            let first = self.stack.len();
            self.stack.extend(
                e.children()
                    .iter()
                    .rev()
                    .map(|&child| (child, world, rotation, enabled)),
            );
            if enabled {
                if let Some(model) = e.model().filter(|m| m.visible) {
                    self.model_ids.push(id);
                    self.models.push((*model, world));
                }
                if self.camera == Some(id) {
                    let mut camera = e
                        .camera()
                        .ok_or_else(|| EngineError("Missing active camera".into()))?
                        .camera
                        .clone();
                    let position = world.transform_point_3d(camera.position());
                    if !camera.set_pose(position, rotation * camera.rotation()) {
                        return Err(EngineError("Invalid camera pose".into()));
                    }
                    self.view = Some(camera);
                }
                if let Some(emitter) = e.particle_emitter() {
                    if self.emitters.len() >= super::MAX_PARTICLE_EMITTERS {
                        return Err(EngineError("Too many active particle emitters".into()));
                    }
                    self.emitters.push(emitter.encode(id, world)?);
                }
                if let Some(light) = e.light() {
                    if self.lights.len() == super::lighting::MAX_LIGHTS {
                        return Err(EngineError(format!(
                            "Scene exceeds {} active lights",
                            super::lighting::MAX_LIGHTS
                        )));
                    }
                    self.lights.push(light.transformed(world, rotation)?);
                }
            }
            if first < self.stack.len() {
                self.parallel_transforms += super::scene_threading::resolve_siblings(
                    &mut self.stack[first..],
                    &self.entities,
                    threading,
                )?;
            }
        }
        Ok(())
    }
}
