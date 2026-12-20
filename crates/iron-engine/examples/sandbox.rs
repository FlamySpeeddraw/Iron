use std::{
    f32::consts::{PI, TAU},
    path::PathBuf,
};

use engine::{
    Camera, CameraController, DirectionalLight, Engine, EngineResult, EntityId,
    FpsCameraController, IblConfig, IblEnvironment, Key, LightComponent, MaterialId, ModelData,
    ModelId, ModelMeshData, ModelVertex, PbrMaterialProperties, Scene, ShaderId, ShadowMap,
    ShadowMapConfig, Skybox, Transform, Vector2, Vector3, Window, WindowConfig, WindowHandler,
};

const GRID_SIZE: usize = 7;
const SPHERE_SPACING: f32 = 2.5;
const SPHERE_SEGMENTS: u32 = 64;
const SPHERE_RINGS: u32 = 32;

fn asset_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(path)
}

fn create_sphere_data(radius: f32, segments: u32, rings: u32) -> ModelData {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for ring in 0..=rings {
        let v = ring as f32 / rings as f32;
        let theta = v * PI;

        let sin_theta = theta.sin();
        let cos_theta = theta.cos();

        for segment in 0..=segments {
            let u = segment as f32 / segments as f32;
            let phi = u * TAU;

            let normal = Vector3::new(sin_theta * phi.cos(), cos_theta, sin_theta * phi.sin());

            vertices.push(ModelVertex::new(
                normal * radius,
                normal,
                Vector2::new(u, 1.0 - v),
            ));
        }
    }

    let stride = segments + 1;

    for ring in 0..rings {
        for segment in 0..segments {
            let a = ring * stride + segment;
            let b = a + stride;
            let c = a + 1;
            let d = b + 1;

            if ring != 0 {
                indices.extend_from_slice(&[a, c, b]);
            }

            if ring != rings - 1 {
                indices.extend_from_slice(&[c, d, b]);
            }
        }
    }

    ModelData {
        source: PathBuf::from("procedural_sphere"),
        meshes: vec![ModelMeshData {
            name: "Sphere".to_owned(),
            vertices,
            indices,
            material_index: None,
        }],
        materials: Vec::new(),
    }
}

struct PbrSphere {
    model: ModelId,
    material: MaterialId,
    metallic: f32,
    roughness: f32,
}

struct PbrExample {
    scene: Scene,
    shader: Option<ShaderId>,
    camera: Camera,
    camera_entity: Option<EntityId>,
    controller: FpsCameraController,
    light_entity: Option<EntityId>,
    spheres: Vec<PbrSphere>,
    albedo: Vector3,
}

impl PbrExample {
    fn new() -> Self {
        Self {
            scene: Scene::with_name("PBR Demonstration"),
            shader: None,
            camera: Camera::default(),
            camera_entity: None,
            controller: FpsCameraController::default(),
            light_entity: None,
            spheres: Vec::new(),
            albedo: Vector3::new(1.0, 0.766, 0.336),
        }
    }

    fn initialize_camera(&mut self) -> EngineResult<()> {
        self.camera.set_position(Vector3::new(0.0, 0.0, 24.0));

        self.camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut config = self.controller.config();

        config.movement_speed = 8.0;

        self.controller.set_config(config);
        self.controller.sync_from_camera(&self.camera);

        let entity = self.scene.create_entity("Camera");

        self.scene.set_camera(entity, self.camera.clone())?;
        self.scene.set_active_camera(entity)?;

        self.camera_entity = Some(entity);

        Ok(())
    }

    fn initialize_lighting(&mut self) -> EngineResult<()> {
        self.scene.set_ambient_light(Vector3::ONE, 0.03);

        let entity = self.scene.create_entity("Directional Light");

        let light = DirectionalLight {
            direction: Vector3::new(-0.5, -1.0, -0.5),
            color: Vector3::ONE,
            intensity: 3.0,
        };

        self.scene
            .set_light(entity, LightComponent::Directional(light))?;

        self.light_entity = Some(entity);

        Ok(())
    }

    fn initialize_environment(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let mut environment = IblEnvironment::from_file(
            &mut ctx,
            asset_path("environments/studio.hdr"),
            IblConfig::default(),
        )?;

        let skybox = match Skybox::new(&mut ctx, environment.environment()?) {
            Ok(skybox) => skybox,

            Err(error) => {
                let _ = environment.destroy(&mut ctx);

                return Err(error);
            }
        };

        self.scene.set_ibl_environment(environment);
        self.scene.set_skybox(skybox);
        self.scene.set_ibl_enabled(true);
        self.scene.set_ibl_intensity(1.0);

        Ok(())
    }

    fn initialize_shadows(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let config = ShadowMapConfig::new(2048)
            .with_extent(15.0)
            .with_distance(40.0)
            .with_clip_planes(0.1, 100.0)
            .with_bias(0.0005)
            .with_normal_bias(0.005)
            .with_pcf_radius(1);

        let shadow_map = ShadowMap::new(&mut ctx, config)?;

        self.scene.set_shadow_map(shadow_map);
        self.scene.set_shadow_target(Vector3::ZERO);
        self.scene.set_shadows_enabled(true);

        Ok(())
    }

    fn initialize_spheres(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let shader = ctx.create_shader_from_files(
            asset_path("shaders/pbr.vert.glsl"),
            asset_path("shaders/pbr.frag.glsl"),
        )?;

        self.shader = Some(shader);

        let data = create_sphere_data(1.0, SPHERE_SEGMENTS, SPHERE_RINGS);

        let center = (GRID_SIZE - 1) as f32 * 0.5;

        for row in 0..GRID_SIZE {
            let metallic = row as f32 / (GRID_SIZE - 1) as f32;

            for column in 0..GRID_SIZE {
                let roughness = column as f32 / (GRID_SIZE - 1) as f32;

                let model = ctx.create_pbr_model(&data, shader)?;

                let material = match ctx.model_material(model, 0) {
                    Ok(material) => material,

                    Err(error) => {
                        let _ = ctx.delete_model(model);

                        return Err(error);
                    }
                };

                self.spheres.push(PbrSphere {
                    model,
                    material,
                    metallic,
                    roughness,
                });

                let properties = PbrMaterialProperties::new(self.albedo, metallic, roughness);

                ctx.set_pbr_material_properties(material, properties)?;

                let position = Vector3::new(
                    (column as f32 - center) * SPHERE_SPACING,
                    (row as f32 - center) * SPHERE_SPACING,
                    0.0,
                );

                let entity = self.scene.create_entity(format!("Sphere {row}-{column}"));

                self.scene
                    .set_transform(entity, Transform::from_position(position))?;

                self.scene.set_model(entity, model)?;
            }
        }

        Ok(())
    }

    fn set_albedo(&mut self, window: &mut Window, albedo: Vector3) -> EngineResult<()> {
        let mut ctx = window.render_context();

        for sphere in &self.spheres {
            let properties = PbrMaterialProperties::new(albedo, sphere.metallic, sphere.roughness);

            ctx.set_pbr_material_properties(sphere.material, properties)?;
        }

        self.albedo = albedo;

        Ok(())
    }

    fn toggle_ibl(&mut self) {
        self.scene.set_ibl_enabled(!self.scene.ibl_enabled());
    }

    fn toggle_shadows(&mut self) {
        self.scene
            .set_shadows_enabled(!self.scene.shadows_enabled());
    }

    fn toggle_light(&mut self) {
        if let Some(id) = self.light_entity
            && let Some(entity) = self.scene.entity_mut(id)
        {
            entity.set_enabled(!entity.is_enabled());
        }
    }

    fn update_camera(&mut self, window: &Window, delta_time: f32) -> EngineResult<()> {
        self.controller
            .update(&mut self.camera, window.input(), delta_time);

        if let Some(entity) = self.camera_entity {
            self.scene.set_transform(
                entity,
                Transform::new(self.camera.position(), self.camera.rotation(), Vector3::ONE),
            )?;
        }

        Ok(())
    }
}

impl WindowHandler for PbrExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        self.initialize_camera()?;
        self.initialize_lighting()?;
        self.initialize_environment(window)?;
        self.initialize_shadows(window)?;
        self.initialize_spheres(window)?;

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        let input = window.input();

        let toggle_ibl = input.is_key_pressed(Key::F1);
        let toggle_light = input.is_key_pressed(Key::F2);
        let toggle_shadows = input.is_key_pressed(Key::F3);

        let gold = input.is_key_pressed(Key::F4);
        let copper = input.is_key_pressed(Key::F5);
        let silver = input.is_key_pressed(Key::F6);
        let dielectric = input.is_key_pressed(Key::F7);

        let close = input.is_key_pressed(Key::Escape);

        if close {
            window.close();

            return Ok(());
        }

        if toggle_ibl {
            self.toggle_ibl();
        }

        if toggle_light {
            self.toggle_light();
        }

        if toggle_shadows {
            self.toggle_shadows();
        }

        if gold {
            self.set_albedo(window, Vector3::new(1.0, 0.766, 0.336))?;
        }

        if copper {
            self.set_albedo(window, Vector3::new(0.955, 0.637, 0.538))?;
        }

        if silver {
            self.set_albedo(window, Vector3::new(0.972, 0.960, 0.915))?;
        }

        if dielectric {
            self.set_albedo(window, Vector3::new(0.5, 0.05, 0.05))?;
        }

        self.update_camera(window, delta_time)?;

        let mut ctx = window.render_context();

        self.scene.render(&mut ctx)
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();

        self.scene.clear();

        if let Some(skybox) = self.scene.remove_skybox()
            && let Err(error) = skybox.destroy(&mut ctx)
        {
            eprintln!("Skybox cleanup failed: {error}");
        }

        if let Some(mut environment) = self.scene.remove_ibl_environment()
            && let Err(error) = environment.destroy(&mut ctx)
        {
            eprintln!("IBL cleanup failed: {error}");
        }

        if let Some(mut shadow_map) = self.scene.remove_shadow_map()
            && let Err(error) = shadow_map.destroy(&mut ctx)
        {
            eprintln!("Shadow map cleanup failed: {error}");
        }

        for sphere in self.spheres.drain(..) {
            if let Err(error) = ctx.delete_model(sphere.model) {
                eprintln!("Model cleanup failed: {error}");
            }
        }

        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("Shader cleanup failed: {error}");
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - PBR Demonstration".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        PbrExample::new(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
