use std::collections::BTreeMap;

use crate::IblEnvironment;

use crate::CullingStats;

use crate::{
    Camera, EngineError, EngineResult, Matrix4, ModelId, RenderContext, Transform, Vector3,
};

use super::{
    CameraComponent, Entity, EntityId, LightComponent, ModelComponent, SceneRenderer,
    entity_id::SceneId,
};

use crate::{ShadowMap, Skybox};

use crate::{CameraView, MultiCameraRenderer};

use crate::{RenderQueue, RenderQueueExecutor, RenderQueueStats, RenderSortMode, ShaderId};

pub struct Scene {
    id: SceneId,
    name: String,
    next_entity_id: u64,
    entities: BTreeMap<u64, Entity>,
    active_camera: Option<EntityId>,
    ambient_color: Vector3,
    ambient_intensity: f32,
    skybox: Option<Skybox>,
    shadow_map: Option<ShadowMap>,
    shadows_enabled: bool,
    shadow_target: Vector3,
    ibl_environment: Option<IblEnvironment>,
    ibl_enabled: bool,
    ibl_intensity: f32,
    frustum_culling_enabled: bool,
    culling_stats: CullingStats,
    pub(crate) render_queue: RenderQueue,
    pub(crate) render_queue_executor: RenderQueueExecutor,
    render_queue_stats: RenderQueueStats,
    threading: Option<super::SceneThreading>,
}

impl Scene {
    pub fn new() -> Self {
        Self::with_name("Scene")
    }

    pub fn with_name(name: impl Into<String>) -> Self {
        Self {
            id: SceneId::new(),
            name: name.into(),
            next_entity_id: 0,
            entities: BTreeMap::new(),
            active_camera: None,
            ambient_color: Vector3::ONE,
            ambient_intensity: 0.15,
            skybox: None,
            shadow_map: None,
            shadows_enabled: true,
            shadow_target: Vector3::ZERO,
            ibl_environment: None,
            ibl_enabled: true,
            ibl_intensity: 1.0,
            frustum_culling_enabled: true,
            culling_stats: CullingStats::new(),
            render_queue: RenderQueue::new(),
            render_queue_executor: RenderQueueExecutor::new(),
            render_queue_stats: RenderQueueStats::new(),
            threading: None,
        }
    }

    pub fn frustum_culling_enabled(&self) -> bool {
        self.frustum_culling_enabled
    }

    pub fn set_frustum_culling_enabled(&mut self, enabled: bool) {
        self.frustum_culling_enabled = enabled;
    }

    pub fn toggle_frustum_culling(&mut self) {
        self.frustum_culling_enabled = !self.frustum_culling_enabled;
    }

    pub fn culling_stats(&self) -> CullingStats {
        self.culling_stats
    }

    pub(crate) fn set_culling_stats(&mut self, stats: CullingStats) {
        self.culling_stats = stats;
    }

    pub fn skybox(&self) -> Option<&Skybox> {
        self.skybox.as_ref()
    }

    pub fn skybox_mut(&mut self) -> Option<&mut Skybox> {
        self.skybox.as_mut()
    }

    pub fn set_skybox(&mut self, skybox: Skybox) -> Option<Skybox> {
        self.skybox.replace(skybox)
    }

    pub fn remove_skybox(&mut self) -> Option<Skybox> {
        self.skybox.take()
    }

    pub fn shadow_map(&self) -> Option<&ShadowMap> {
        self.shadow_map.as_ref()
    }

    pub fn shadow_map_mut(&mut self) -> Option<&mut ShadowMap> {
        self.shadow_map.as_mut()
    }

    pub fn set_shadow_map(&mut self, shadow_map: ShadowMap) -> Option<ShadowMap> {
        self.shadow_map.replace(shadow_map)
    }

    pub fn remove_shadow_map(&mut self) -> Option<ShadowMap> {
        self.shadow_map.take()
    }

    pub fn ibl_environment(&self) -> Option<&IblEnvironment> {
        self.ibl_environment.as_ref()
    }

    pub fn ibl_environment_mut(&mut self) -> Option<&mut IblEnvironment> {
        self.ibl_environment.as_mut()
    }

    pub fn set_ibl_environment(&mut self, environment: IblEnvironment) -> Option<IblEnvironment> {
        self.ibl_environment.replace(environment)
    }

    pub fn remove_ibl_environment(&mut self) -> Option<IblEnvironment> {
        self.ibl_environment.take()
    }

    pub fn ibl_enabled(&self) -> bool {
        self.ibl_enabled
    }

    pub fn set_ibl_enabled(&mut self, enabled: bool) {
        self.ibl_enabled = enabled;
    }

    pub fn has_ibl(&self) -> bool {
        self.ibl_enabled
            && self
                .ibl_environment
                .as_ref()
                .is_some_and(IblEnvironment::is_valid)
    }

    pub fn ibl_intensity(&self) -> f32 {
        self.ibl_intensity
    }

    pub fn set_ibl_intensity(&mut self, intensity: f32) -> bool {
        if !intensity.is_finite() || intensity < 0.0 {
            return false;
        }

        self.ibl_intensity = intensity;

        true
    }

    pub fn shadows_enabled(&self) -> bool {
        self.shadows_enabled
    }

    pub fn set_shadows_enabled(&mut self, enabled: bool) {
        self.shadows_enabled = enabled;
    }

    pub fn has_shadows(&self) -> bool {
        self.shadows_enabled && self.shadow_map.as_ref().is_some_and(ShadowMap::is_valid)
    }

    pub fn shadow_target(&self) -> Vector3 {
        self.shadow_target
    }

    pub fn set_shadow_target(&mut self, target: Vector3) -> bool {
        if !target.is_finite() {
            return false;
        }

        self.shadow_target = target;

        true
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    pub fn create_entity(&mut self, name: impl Into<String>) -> EntityId {
        let index = self.next_entity_id;

        self.next_entity_id = self
            .next_entity_id
            .checked_add(1)
            .expect("Entity identifier overflow");

        let id = EntityId::new(self.id, index);

        self.entities.insert(index, Entity::new(id, name.into()));

        id
    }

    pub fn contains(&self, id: EntityId) -> bool {
        self.entity(id).is_some()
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

    pub fn entities_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.entities.values_mut()
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    pub fn find_entity(&self, name: &str) -> Option<EntityId> {
        self.entities
            .values()
            .find(|entity| entity.name() == name)
            .map(Entity::id)
    }

    pub fn root_entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities
            .values()
            .filter(|entity| entity.parent().is_none())
    }

    pub fn set_transform(&mut self, id: EntityId, transform: Transform) -> EngineResult<()> {
        if !transform.is_valid() {
            return Err(EngineError::InvalidSceneTransform);
        }

        self.entity_mut(id)
            .ok_or(EngineError::InvalidEntity)?
            .transform_mut()
            .set_local(transform);

        Ok(())
    }

    pub fn set_model(&mut self, id: EntityId, model: ModelId) -> EngineResult<()> {
        self.entity_mut(id)
            .ok_or(EngineError::InvalidEntity)?
            .set_model(ModelComponent::new(model));

        Ok(())
    }

    pub fn set_camera(&mut self, id: EntityId, camera: Camera) -> EngineResult<()> {
        let transform = Transform::new(camera.position(), camera.rotation(), Vector3::ONE);

        let entity = self.entity_mut(id).ok_or(EngineError::InvalidEntity)?;

        entity.transform_mut().set_local(transform);
        entity.set_camera(CameraComponent::new(camera));

        if self.active_camera.is_none() {
            self.active_camera = Some(id);
        }

        Ok(())
    }

    pub fn set_light(&mut self, id: EntityId, light: LightComponent) -> EngineResult<()> {
        self.entity_mut(id)
            .ok_or(EngineError::InvalidEntity)?
            .set_light(light);

        Ok(())
    }

    pub fn set_active_camera(&mut self, id: EntityId) -> EngineResult<()> {
        let entity = self.entity(id).ok_or(EngineError::InvalidEntity)?;

        if entity.camera().is_none() {
            return Err(EngineError::SceneCameraNotFound);
        }

        self.active_camera = Some(id);

        Ok(())
    }

    pub fn active_camera(&self) -> Option<EntityId> {
        self.active_camera.filter(|&id| {
            self.entity(id)
                .is_some_and(|entity| entity.camera().is_some())
        })
    }

    pub fn clear_active_camera(&mut self) {
        self.active_camera = None;
    }

    pub fn ambient_color(&self) -> Vector3 {
        self.ambient_color
    }

    pub fn ambient_intensity(&self) -> f32 {
        self.ambient_intensity
    }

    pub fn set_ambient_light(&mut self, color: Vector3, intensity: f32) -> bool {
        if !color.is_finite()
            || color.x < 0.0
            || color.y < 0.0
            || color.z < 0.0
            || !intensity.is_finite()
            || intensity < 0.0
        {
            return false;
        }

        self.ambient_color = color;
        self.ambient_intensity = intensity;

        true
    }

    pub fn set_parent(&mut self, child: EntityId, parent: Option<EntityId>) -> EngineResult<()> {
        let old_parent = self
            .entity(child)
            .ok_or(EngineError::InvalidEntity)?
            .parent();

        if let Some(parent_id) = parent {
            if !self.contains(parent_id) {
                return Err(EngineError::InvalidEntity);
            }

            let mut current = Some(parent_id);

            while let Some(id) = current {
                if id == child {
                    return Err(EngineError::SceneHierarchyCycle);
                }

                current = self.entity(id).ok_or(EngineError::InvalidEntity)?.parent();
            }
        }

        if old_parent == parent {
            return Ok(());
        }

        if let Some(old_parent) = old_parent {
            self.entity_mut(old_parent)
                .ok_or(EngineError::InvalidEntity)?
                .remove_child(child);
        }

        if let Some(parent_id) = parent {
            self.entity_mut(parent_id)
                .ok_or(EngineError::InvalidEntity)?
                .add_child(child);
        }

        self.entity_mut(child)
            .ok_or(EngineError::InvalidEntity)?
            .set_parent(parent);

        Ok(())
    }

    pub fn is_entity_enabled(&self, id: EntityId) -> bool {
        let mut current = Some(id);

        while let Some(id) = current {
            let Some(entity) = self.entity(id) else {
                return false;
            };

            if !entity.is_enabled() {
                return false;
            }

            current = entity.parent();
        }

        true
    }

    pub fn destroy_entity(&mut self, id: EntityId) -> EngineResult<()> {
        let parent = self.entity(id).ok_or(EngineError::InvalidEntity)?.parent();

        let mut stack = vec![id];
        let mut removed = Vec::new();

        while let Some(current) = stack.pop() {
            let entity = self.entity(current).ok_or(EngineError::InvalidEntity)?;

            stack.extend_from_slice(entity.children());
            removed.push(current);
        }

        if let Some(parent) = parent {
            self.entity_mut(parent)
                .ok_or(EngineError::InvalidEntity)?
                .remove_child(id);
        }

        for current in removed.into_iter().rev() {
            if self.active_camera == Some(current) {
                self.active_camera = None;
            }

            self.entities.remove(&current.index());
        }

        Ok(())
    }

    pub fn update_world_transforms(&mut self) -> EngineResult<()> {
        if self
            .threading()
            .is_some_and(|threading| threading.config().parallel_transforms)
        {
            return super::scene_parallel_transforms::SceneParallelTransforms::update(self);
        }

        let mut stack: Vec<(EntityId, Matrix4)> = self
            .root_entities()
            .map(|entity| (entity.id(), Matrix4::IDENTITY))
            .collect();

        let mut updated = 0;

        while let Some((id, parent_world)) = stack.pop() {
            let entity = self.entity_mut(id).ok_or(EngineError::InvalidEntity)?;

            if !entity.transform().local().is_valid() {
                return Err(EngineError::InvalidSceneTransform);
            }

            let world = parent_world * entity.transform().local_matrix();

            if !world.is_finite() {
                return Err(EngineError::InvalidSceneTransform);
            }

            entity.transform_mut().set_world_matrix(world);

            stack.extend(entity.children().iter().map(|&child| (child, world)));

            updated += 1;
        }

        if updated != self.entities.len() {
            return Err(EngineError::SceneHierarchyCycle);
        }

        Ok(())
    }

    pub fn clear(&mut self) {
        self.entities.clear();
        self.active_camera = None;
    }

    pub fn render(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        SceneRenderer::render(self, ctx)
    }

    pub fn render_with_post_processing(
        &mut self,
        ctx: &mut crate::RenderContext<'_>,
        pipeline: &mut crate::PostProcessPipeline,
    ) -> crate::EngineResult<()> {
        pipeline.render(ctx, |ctx| self.render(ctx))
    }

    pub fn render_with_hdr(
        &mut self,
        ctx: &mut crate::RenderContext<'_>,
        pipeline: &mut crate::HdrPipeline,
    ) -> crate::EngineResult<()> {
        pipeline.render(ctx, |ctx| super::SceneRenderer::render_hdr(self, ctx))
    }

    pub fn render_with_bloom(
        &mut self,
        ctx: &mut crate::RenderContext<'_>,
        pipeline: &mut crate::HdrPipeline,
        bloom: &mut crate::Bloom,
    ) -> crate::EngineResult<()> {
        pipeline.render_with_bloom(ctx, bloom, |ctx| {
            super::SceneRenderer::render_hdr(self, ctx)
        })
    }

    pub fn render_with_graph(
        &mut self,
        ctx: &mut RenderContext<'_>,
        graph: &mut crate::SceneRenderGraph,
    ) -> crate::RenderGraphResult<()> {
        graph.render(self, ctx)
    }

    pub fn render_with_graph_hdr(
        &mut self,
        ctx: &mut RenderContext<'_>,
        graph: &mut crate::SceneRenderGraph,
        pipeline: &mut crate::HdrPipeline,
    ) -> crate::RenderGraphResult<()> {
        graph.render_with_hdr(self, ctx, pipeline)
    }

    pub fn render_with_graph_bloom(
        &mut self,
        ctx: &mut RenderContext<'_>,
        graph: &mut crate::SceneRenderGraph,
        pipeline: &mut crate::HdrPipeline,
        bloom: &mut crate::Bloom,
    ) -> crate::RenderGraphResult<()> {
        graph.render_with_bloom(self, ctx, pipeline, bloom)
    }

    pub fn render_with_hdr_graph(
        &mut self,
        ctx: &mut RenderContext<'_>,
        graph: &mut crate::HdrRenderGraph,
    ) -> crate::RenderGraphResult<()> {
        graph.render(ctx, |ctx| super::SceneRenderer::render_hdr(self, ctx))
    }

    pub fn render_views(
        &mut self,
        ctx: &mut RenderContext<'_>,
        renderer: &mut MultiCameraRenderer,
        views: &mut [CameraView<EntityId>],
        restore_camera: EntityId,
    ) -> EngineResult<()> {
        let result = renderer.render(ctx, views, |ctx, camera, _viewport| {
            self.set_active_camera(*camera)?;

            self.render(ctx)
        });

        let restore_result = self.set_active_camera(restore_camera);

        result.and(restore_result)
    }

    pub fn render_queue(&self) -> &RenderQueue {
        &self.render_queue
    }

    pub fn render_queue_stats(&self) -> RenderQueueStats {
        self.render_queue_stats
    }

    pub(crate) fn set_render_queue_stats(&mut self, stats: RenderQueueStats) {
        self.render_queue_stats = stats;
    }

    pub fn render_sort_mode(&self) -> RenderSortMode {
        self.render_queue.sort_mode()
    }

    pub fn set_render_sort_mode(&mut self, mode: RenderSortMode) {
        self.render_queue.set_sort_mode(mode);
    }

    pub fn automatic_instancing_enabled(&self) -> bool {
        self.render_queue_executor.instancing_enabled()
    }

    pub fn set_automatic_instancing_enabled(&mut self, enabled: bool) {
        self.render_queue_executor.set_instancing_enabled(enabled);
    }

    pub fn toggle_automatic_instancing(&mut self) {
        self.render_queue_executor.toggle_instancing();
    }

    pub fn minimum_instance_count(&self) -> usize {
        self.render_queue_executor.instancing().minimum_instances()
    }

    pub fn set_minimum_instance_count(&mut self, count: usize) {
        self.render_queue_executor
            .instancing_mut()
            .set_minimum_instances(count);
    }

    pub fn register_instancing_shader(&mut self, shader: ShaderId) -> bool {
        self.render_queue_executor
            .register_instancing_shader(shader)
    }

    pub fn unregister_instancing_shader(&mut self, shader: ShaderId) -> bool {
        self.render_queue_executor
            .unregister_instancing_shader(shader)
    }

    pub fn supports_instancing(&self, shader: ShaderId) -> bool {
        self.render_queue_executor.supports_instancing(shader)
    }

    pub fn instancing_shader_count(&self) -> usize {
        self.render_queue_executor.instancing_shader_count()
    }

    pub fn instance_buffer_capacity(&self, ctx: &RenderContext<'_>) -> EngineResult<usize> {
        self.render_queue_executor.instancing().capacity(ctx)
    }

    pub fn destroy_render_queue(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        self.render_queue_executor.destroy(ctx)?;

        self.render_queue.clear();
        self.render_queue_stats.reset();

        Ok(())
    }

    pub fn enable_multithreading(
        &mut self,
        config: super::SceneThreadingConfig,
    ) -> crate::ThreadPoolResult<()> {
        self.threading = Some(super::SceneThreading::new(config)?);

        Ok(())
    }

    pub fn disable_multithreading(&mut self) {
        self.threading = None;
    }

    pub fn multithreading_enabled(&self) -> bool {
        self.threading.is_some()
    }

    pub fn threading(&self) -> Option<&super::SceneThreading> {
        self.threading.as_ref()
    }

    pub fn threading_config(&self) -> Option<super::SceneThreadingConfig> {
        self.threading.as_ref().map(super::SceneThreading::config)
    }

    pub fn worker_count(&self) -> usize {
        self.threading
            .as_ref()
            .map_or(0, super::SceneThreading::worker_count)
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_entity() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Player");

        assert_eq!(scene.entity_count(), 1);
        assert!(scene.contains(id));
        assert_eq!(scene.entity(id).unwrap().name(), "Player",);
    }

    #[test]
    fn reject_foreign_entity() {
        let mut first = Scene::new();
        let second = Scene::new();

        let id = first.create_entity("Player");

        assert!(!second.contains(id));
    }

    #[test]
    fn unique_entity_ids() {
        let mut scene = Scene::new();

        let first = scene.create_entity("First");
        let second = scene.create_entity("Second");

        assert_ne!(first, second);
    }

    #[test]
    fn destroyed_ids_are_not_reused() {
        let mut scene = Scene::new();

        let first = scene.create_entity("First");

        scene.destroy_entity(first).unwrap();

        let second = scene.create_entity("Second");

        assert_ne!(first, second);
        assert!(!scene.contains(first));
    }

    #[test]
    fn find_entity_by_name() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Camera");

        assert_eq!(scene.find_entity("Camera"), Some(id),);
    }

    #[test]
    fn parent_child_relationship() {
        let mut scene = Scene::new();

        let parent = scene.create_entity("Parent");
        let child = scene.create_entity("Child");

        scene.set_parent(child, Some(parent)).unwrap();

        assert_eq!(scene.entity(child).unwrap().parent(), Some(parent),);

        assert_eq!(scene.entity(parent).unwrap().children(), &[child],);
    }

    #[test]
    fn reject_self_parent() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Entity");

        assert!(matches!(
            scene.set_parent(id, Some(id)),
            Err(EngineError::SceneHierarchyCycle),
        ));
    }

    #[test]
    fn reject_hierarchy_cycle() {
        let mut scene = Scene::new();

        let a = scene.create_entity("A");
        let b = scene.create_entity("B");
        let c = scene.create_entity("C");

        scene.set_parent(b, Some(a)).unwrap();
        scene.set_parent(c, Some(b)).unwrap();

        assert!(matches!(
            scene.set_parent(a, Some(c)),
            Err(EngineError::SceneHierarchyCycle),
        ));
    }

    #[test]
    fn detach_child() {
        let mut scene = Scene::new();

        let parent = scene.create_entity("Parent");
        let child = scene.create_entity("Child");

        scene.set_parent(child, Some(parent)).unwrap();
        scene.set_parent(child, None).unwrap();

        assert!(scene.entity(parent).unwrap().children().is_empty());

        assert_eq!(scene.entity(child).unwrap().parent(), None,);
    }

    #[test]
    fn reparent_child() {
        let mut scene = Scene::new();

        let first = scene.create_entity("First");
        let second = scene.create_entity("Second");
        let child = scene.create_entity("Child");

        scene.set_parent(child, Some(first)).unwrap();
        scene.set_parent(child, Some(second)).unwrap();

        assert!(scene.entity(first).unwrap().children().is_empty());

        assert_eq!(scene.entity(second).unwrap().children(), &[child],);
    }

    #[test]
    fn world_transform_translation() {
        let mut scene = Scene::new();

        let parent = scene.create_entity("Parent");
        let child = scene.create_entity("Child");

        scene
            .set_transform(
                parent,
                Transform::from_position(Vector3::new(10.0, 0.0, 0.0)),
            )
            .unwrap();

        scene
            .set_transform(child, Transform::from_position(Vector3::new(2.0, 3.0, 4.0)))
            .unwrap();

        scene.set_parent(child, Some(parent)).unwrap();

        scene.update_world_transforms().unwrap();

        let world = scene.entity(child).unwrap().transform().world_matrix();

        assert_eq!(world.w_axis.x, 12.0);
        assert_eq!(world.w_axis.y, 3.0);
        assert_eq!(world.w_axis.z, 4.0);
    }

    #[test]
    fn disabled_parent_disables_child() {
        let mut scene = Scene::new();

        let parent = scene.create_entity("Parent");
        let child = scene.create_entity("Child");

        scene.set_parent(child, Some(parent)).unwrap();

        scene.entity_mut(parent).unwrap().set_enabled(false);

        assert!(!scene.is_entity_enabled(child));

        assert!(scene.entity(child).unwrap().is_enabled());
    }

    #[test]
    fn destroy_entity_subtree() {
        let mut scene = Scene::new();

        let parent = scene.create_entity("Parent");
        let child = scene.create_entity("Child");
        let grandchild = scene.create_entity("Grandchild");

        scene.set_parent(child, Some(parent)).unwrap();
        scene.set_parent(grandchild, Some(child)).unwrap();

        scene.destroy_entity(parent).unwrap();

        assert!(scene.is_empty());
    }

    #[test]
    fn destroy_child_updates_parent() {
        let mut scene = Scene::new();

        let parent = scene.create_entity("Parent");
        let child = scene.create_entity("Child");

        scene.set_parent(child, Some(parent)).unwrap();
        scene.destroy_entity(child).unwrap();

        assert!(scene.entity(parent).unwrap().children().is_empty());
    }

    #[test]
    fn active_camera() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Camera");

        scene.set_camera(id, Camera::default()).unwrap();

        assert_eq!(scene.active_camera(), Some(id));
    }

    #[test]
    fn destroy_active_camera() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Camera");

        scene.set_camera(id, Camera::default()).unwrap();

        scene.destroy_entity(id).unwrap();

        assert_eq!(scene.active_camera(), None);
    }

    #[test]
    fn reject_entity_without_camera() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Entity");

        assert!(matches!(
            scene.set_active_camera(id),
            Err(EngineError::SceneCameraNotFound),
        ));
    }

    #[test]
    fn clear_scene() {
        let mut scene = Scene::new();

        let id = scene.create_entity("Camera");

        scene.set_camera(id, Camera::default()).unwrap();

        scene.clear();

        assert!(scene.is_empty());
        assert_eq!(scene.active_camera(), None);
    }

    #[test]
    fn default_shadow_state() {
        let scene = Scene::new();

        assert!(scene.shadows_enabled());
        assert!(scene.shadow_map().is_none());
        assert!(!scene.has_shadows());
        assert_eq!(scene.shadow_target(), Vector3::ZERO);
    }

    #[test]
    fn toggle_shadows() {
        let mut scene = Scene::new();

        scene.set_shadows_enabled(false);

        assert!(!scene.shadows_enabled());

        scene.set_shadows_enabled(true);

        assert!(scene.shadows_enabled());
    }

    #[test]
    fn update_shadow_target() {
        let mut scene = Scene::new();

        let target = Vector3::new(10.0, 0.0, 5.0);

        assert!(scene.set_shadow_target(target));
        assert_eq!(scene.shadow_target(), target);
    }

    #[test]
    fn reject_invalid_shadow_target() {
        let mut scene = Scene::new();

        assert!(!scene.set_shadow_target(Vector3::new(f32::NAN, 0.0, 0.0),));

        assert_eq!(scene.shadow_target(), Vector3::ZERO);
    }
}
