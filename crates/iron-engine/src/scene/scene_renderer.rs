use std::{collections::HashMap, mem};

use crate::{
    Camera, CullingStats, DirectionalLight, EngineError, EngineResult, FrustumCuller, MaterialId,
    Matrix4, MeshId, ModelId, PointLight, RenderCommand, RenderContext, RenderQueue, RenderState,
    ShaderId, ShadowMap, SpotLight, Transform, Vector3,
};

use super::{LightComponent, Scene};

const SHADOW_TEXTURE_UNIT: u32 = 6;

struct SceneLights {
    directional: DirectionalLight,
    point: PointLight,
    spot: SpotLight,
}

impl Default for SceneLights {
    fn default() -> Self {
        Self {
            directional: DirectionalLight {
                intensity: 0.0,
                ..DirectionalLight::default()
            },
            point: PointLight {
                intensity: 0.0,
                ..PointLight::default()
            },
            spot: SpotLight {
                intensity: 0.0,
                ..SpotLight::default()
            },
        }
    }
}

struct CachedModelPart {
    mesh: MeshId,
    material: MaterialId,
    shader: ShaderId,
    render_state: RenderState,
}

struct CachedModel {
    bounds: crate::Aabb,
    parts: Vec<CachedModelPart>,
}

pub(super) struct SceneRenderFrame {
    camera: Camera,
    lights: SceneLights,
    shadows_enabled: bool,
}

pub struct SceneRenderer;

impl SceneRenderer {
    pub fn render(scene: &mut Scene, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        Self::render_internal(scene, ctx, false)
    }

    pub fn render_hdr(scene: &mut Scene, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        Self::render_internal(scene, ctx, true)
    }

    fn render_internal(
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        hdr_output: bool,
    ) -> EngineResult<()> {
        let frame = Self::prepare_frame(scene, ctx)?;

        Self::execute_shadow_pass(scene, ctx, &frame)?;
        ctx.profile_render_pass("scene.camera", |ctx| Self::execute_camera_pass(ctx, &frame))?;
        ctx.profile_render_pass("scene.lighting", |ctx| {
            Self::execute_lighting_pass(scene, ctx, &frame, hdr_output)
        })?;
        ctx.profile_render_pass("scene.skybox", |ctx| {
            Self::execute_skybox_pass(scene, ctx, &frame)
        })
    }

    pub(super) fn prepare_frame(
        scene: &mut Scene,
        ctx: &RenderContext<'_>,
    ) -> EngineResult<SceneRenderFrame> {
        let _scope = ctx.cpu_profiler().scope("scene.prepare");
        scene.set_culling_stats(CullingStats::new());
        scene.set_render_queue_stats(Default::default());

        scene.update_world_transforms()?;

        let camera = Self::resolve_camera(scene, ctx.viewport_aspect_ratio())?;

        let lights = Self::collect_lights(scene)?;

        let shadows_enabled = scene.has_shadows() && lights.directional.intensity > 0.0;

        Ok(SceneRenderFrame {
            camera,
            lights,
            shadows_enabled,
        })
    }

    pub(super) fn execute_shadow_pass(
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        frame: &SceneRenderFrame,
    ) -> EngineResult<()> {
        if !frame.shadows_enabled {
            return Ok(());
        }

        let target = scene.shadow_target();

        let shadow_map = scene
            .shadow_map_mut()
            .ok_or(EngineError::ShadowMapDestroyed)?;

        shadow_map.update(frame.lights.directional.direction, target)?;

        Self::render_shadow_pass(scene, ctx)
    }

    pub(super) fn execute_camera_pass(
        ctx: &mut RenderContext<'_>,
        frame: &SceneRenderFrame,
    ) -> EngineResult<()> {
        ctx.update_camera_uniform_buffer(&frame.camera)
    }

    pub(super) fn execute_lighting_pass(
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        frame: &SceneRenderFrame,
        hdr_output: bool,
    ) -> EngineResult<()> {
        Self::render_lighting_pass(
            scene,
            ctx,
            &frame.camera,
            &frame.lights,
            frame.shadows_enabled,
            hdr_output,
        )
    }

    pub(super) fn execute_skybox_pass(
        scene: &Scene,
        ctx: &mut RenderContext<'_>,
        frame: &SceneRenderFrame,
    ) -> EngineResult<()> {
        if let Some(skybox) = scene.skybox() {
            skybox.render(ctx, &frame.camera)?;
        }

        Ok(())
    }

    fn cache_model(ctx: &RenderContext<'_>, id: ModelId) -> EngineResult<CachedModel> {
        let bounds = ctx.model_bounds(id)?;
        let mesh_count = ctx.model_mesh_count(id)?;

        let mut parts = Vec::with_capacity(mesh_count);

        for index in 0..mesh_count {
            let (mesh, material) = ctx.model_part(id, index)?;

            parts.push(CachedModelPart {
                mesh,
                material,
                shader: ctx.material_shader(material)?,
                render_state: ctx.material_render_state(material)?,
            });
        }

        Ok(CachedModel { bounds, parts })
    }

    fn collect_render_commands(
        scene: &Scene,
        ctx: &RenderContext<'_>,
        camera: &Camera,
        queue: &mut RenderQueue,
    ) -> EngineResult<CullingStats> {
        if scene
            .threading()
            .is_some_and(|threading| threading.config().parallel_render_queue)
        {
            return super::scene_parallel_render_queue::SceneParallelRenderQueue::collect(
                scene, ctx, camera, queue,
            );
        }

        queue.clear();

        let mut stats = CullingStats::new();

        let mut model_cache = HashMap::<ModelId, CachedModel>::new();

        let culler = if scene.frustum_culling_enabled() {
            FrustumCuller::new(camera)
        } else {
            None
        };

        let view = camera.view_matrix();

        for entity in scene.entities() {
            let Some(model) = entity.model() else {
                continue;
            };

            if !model.visible || !scene.is_entity_enabled(entity.id()) {
                continue;
            }

            let cached = match model_cache.entry(model.model) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),

                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(Self::cache_model(ctx, model.model)?)
                }
            };

            let world = entity.transform().world_matrix();
            let mesh_count = cached.parts.len();

            if let Some(culler) = &culler
                && culler.is_culled(cached.bounds, world)
            {
                stats.record_culled(mesh_count);

                continue;
            }

            let center = world.transform_point_3d(cached.bounds.center());

            let depth = -view.transform_point_3d(center).z;

            for part in &cached.parts {
                let command = RenderCommand::new(
                    part.mesh,
                    part.material,
                    part.shader,
                    world,
                    part.render_state,
                    depth,
                );

                if !queue.push(command) {
                    return Err(EngineError::InvalidSceneTransform);
                }
            }

            stats.record_rendered(mesh_count);
        }

        Ok(stats)
    }

    fn render_lighting_pass(
        scene: &mut Scene,
        ctx: &mut RenderContext<'_>,
        camera: &Camera,
        lights: &SceneLights,
        shadows_enabled: bool,
        hdr_output: bool,
    ) -> EngineResult<()> {
        let mut queue = mem::take(&mut scene.render_queue);

        let mut executor = mem::take(&mut scene.render_queue_executor);

        let result = (|| {
            let culling_stats = Self::collect_render_commands(scene, ctx, camera, &mut queue)?;

            scene.set_culling_stats(culling_stats);

            let shadow_map = if shadows_enabled {
                scene.shadow_map()
            } else {
                None
            };

            let stats = executor.execute_with(ctx, &mut queue, |ctx, shader| {
                Self::configure_shader(ctx, shader, scene, camera, lights)?;

                Self::configure_shadows(ctx, shader, shadow_map)?;

                Self::configure_ibl(ctx, shader, scene)?;

                Self::configure_hdr(ctx, shader, hdr_output)?;

                Ok(())
            })?;

            scene.set_render_queue_stats(stats);

            Ok(())
        })();

        scene.render_queue = queue;
        scene.render_queue_executor = executor;

        result
    }

    fn render_shadow_pass(scene: &Scene, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let shadow_map = scene.shadow_map().ok_or(EngineError::ShadowMapDestroyed)?;

        ctx.unbind_texture(SHADOW_TEXTURE_UNIT)?;

        shadow_map.render(ctx, |ctx, shadow| {
            for entity in scene.entities() {
                let Some(model) = entity.model() else {
                    continue;
                };

                if !model.visible || !scene.is_entity_enabled(entity.id()) {
                    continue;
                }

                let world = entity.transform().world_matrix();

                shadow.draw_model(ctx, model.model, world)?;
            }

            Ok(())
        })
    }

    fn configure_shadows(
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        shadow_map: Option<&ShadowMap>,
    ) -> EngineResult<()> {
        match ctx.set_uniform_bool(shader, "uShadowsEnabled", false) {
            Ok(()) => {}

            Err(EngineError::UniformNotFound { .. }) => {
                return Ok(());
            }

            Err(error) => {
                return Err(error);
            }
        }

        if let Some(shadow_map) = shadow_map {
            shadow_map.apply(ctx, shader, SHADOW_TEXTURE_UNIT)?;
        }

        Ok(())
    }

    fn configure_ibl(
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        scene: &Scene,
    ) -> EngineResult<()> {
        match ctx.set_uniform_bool(shader, "uIblEnabled", false) {
            Ok(()) => {}

            Err(EngineError::UniformNotFound { .. }) => {
                return Ok(());
            }

            Err(error) => {
                return Err(error);
            }
        }

        ctx.set_uniform_int(shader, "uIrradianceMap", 7)?;

        ctx.set_uniform_int(shader, "uPrefilterMap", 8)?;

        ctx.set_uniform_int(shader, "uBrdfLut", 9)?;

        if scene.has_ibl()
            && let Some(environment) = scene.ibl_environment()
        {
            environment.apply(ctx, shader, scene.ibl_intensity())?;
        }

        Ok(())
    }

    fn configure_hdr(
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        enabled: bool,
    ) -> EngineResult<()> {
        match ctx.set_uniform_bool(shader, "uHdrOutput", enabled) {
            Ok(()) => Ok(()),

            Err(EngineError::UniformNotFound { .. }) => Ok(()),

            Err(error) => Err(error),
        }
    }

    fn resolve_camera(scene: &Scene, aspect_ratio: f32) -> EngineResult<Camera> {
        let id = scene
            .active_camera()
            .ok_or(EngineError::SceneCameraNotFound)?;

        if !scene.is_entity_enabled(id) {
            return Err(EngineError::SceneCameraNotFound);
        }

        let entity = scene.entity(id).ok_or(EngineError::InvalidEntity)?;

        let component = entity.camera().ok_or(EngineError::SceneCameraNotFound)?;

        let transform = Transform::from_matrix(entity.transform().world_matrix())
            .ok_or(EngineError::InvalidSceneCameraTransform)?;

        let mut camera = component.camera.clone();

        if !camera.set_pose(transform.position, transform.rotation) {
            return Err(EngineError::InvalidSceneCameraTransform);
        }

        if !camera.set_aspect_ratio(aspect_ratio) {
            return Err(EngineError::InvalidSceneCameraTransform);
        }

        Ok(camera)
    }

    fn collect_lights(scene: &Scene) -> EngineResult<SceneLights> {
        let mut lights = SceneLights::default();

        let mut has_directional = false;
        let mut has_point = false;
        let mut has_spot = false;

        for entity in scene.entities() {
            let Some(light) = entity.light() else {
                continue;
            };

            if !scene.is_entity_enabled(entity.id()) {
                continue;
            }

            let world = entity.transform().world_matrix();

            match light {
                LightComponent::Directional(light) if !has_directional => {
                    let mut light = *light;

                    light.direction = Self::world_direction(world, light.direction)?;

                    lights.directional = light;
                    has_directional = true;
                }

                LightComponent::Point(light) if !has_point => {
                    let mut light = *light;

                    light.position = Self::world_position(world, light.position)?;

                    lights.point = light;
                    has_point = true;
                }

                LightComponent::Spot(light) if !has_spot => {
                    let mut light = *light;

                    light.position = Self::world_position(world, light.position)?;

                    light.direction = Self::world_direction(world, light.direction)?;

                    lights.spot = light;
                    has_spot = true;
                }

                _ => {}
            }

            if has_directional && has_point && has_spot {
                break;
            }
        }

        Ok(lights)
    }

    fn world_position(world: Matrix4, position: Vector3) -> EngineResult<Vector3> {
        let position = world.transform_point_3d(position);

        if !position.is_finite() {
            return Err(EngineError::InvalidSceneTransform);
        }

        Ok(position)
    }

    fn world_direction(world: Matrix4, direction: Vector3) -> EngineResult<Vector3> {
        let transform = Transform::from_matrix(world).ok_or(EngineError::InvalidSceneTransform)?;

        (transform.rotation * direction)
            .try_normalized()
            .ok_or(EngineError::InvalidSceneTransform)
    }

    fn configure_shader(
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        scene: &Scene,
        camera: &Camera,
        lights: &SceneLights,
    ) -> EngineResult<()> {
        if ctx.shader_uses_camera_uniform_buffer(shader)? {
            ctx.bind_camera_uniform_block(shader)?;
        } else {
            ctx.set_uniform_mat4(shader, "uView", camera.view_matrix().to_array())?;

            ctx.set_uniform_mat4(shader, "uProjection", camera.projection_matrix().to_array())?;

            ctx.set_uniform_vec3(shader, "uCameraPosition", camera.position().to_array())?;
        }

        ctx.set_uniform_vec3(shader, "uAmbientColor", scene.ambient_color().to_array())?;

        ctx.set_uniform_float(shader, "uAmbientIntensity", scene.ambient_intensity())?;

        ctx.set_uniform_directional_light(shader, "uDirectionalLight", &lights.directional)?;

        ctx.set_uniform_point_light(shader, "uPointLight", &lights.point)?;

        ctx.set_uniform_spot_light(shader, "uSpotLight", &lights.spot)?;

        Ok(())
    }
}
