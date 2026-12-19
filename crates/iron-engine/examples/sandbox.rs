use std::path::PathBuf;

use engine::{
    Camera, DirectionalLight, Engine, EngineResult, EntityId, LightComponent, ModelId, Scene,
    ShaderId, ShadowMap, ShadowMapConfig, Transform, Vector3, Window, WindowConfig, WindowHandler,
};

struct ShadowMappingExample {
    scene: Scene,
    shader: Option<ShaderId>,
    floor: Option<ModelId>,
    cube: Option<ModelId>,
    light: Option<EntityId>,
    elapsed: f32,
}

impl ShadowMappingExample {
    fn new() -> Self {
        Self {
            scene: Scene::with_name("Shadow Mapping"),
            shader: None,
            floor: None,
            cube: None,
            light: None,
            elapsed: 0.0,
        }
    }

    fn assets_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
    }
}

impl WindowHandler for ShadowMappingExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let assets = Self::assets_path();

        let shader = ctx.create_shader_from_files(
            assets.join("shaders/lighting.vert.glsl"),
            assets.join("shaders/lighting.frag.glsl"),
        )?;

        self.shader = Some(shader);

        let floor = ctx.load_model(assets.join("models/shadow/floor.obj"), shader)?;

        self.floor = Some(floor);

        let cube = ctx.load_model(assets.join("models/shadow/cube.obj"), shader)?;

        self.cube = Some(cube);

        let mut camera = Camera::default();

        camera.set_position(Vector3::new(18.0, 14.0, 22.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let camera_entity = self.scene.create_entity("Camera");

        self.scene.set_camera(camera_entity, camera)?;

        self.scene.set_active_camera(camera_entity)?;

        let floor_entity = self.scene.create_entity("Floor");

        self.scene.set_model(floor_entity, floor)?;

        for x in -2..=2 {
            for z in -2..=2 {
                let entity = self.scene.create_entity(format!("Cube {x} {z}"));

                self.scene.set_model(entity, cube)?;

                self.scene.set_transform(
                    entity,
                    Transform::from_position(Vector3::new(x as f32 * 4.0, 1.0, z as f32 * 4.0)),
                )?;
            }
        }

        let light_entity = self.scene.create_entity("Sun");

        self.scene.set_light(
            light_entity,
            LightComponent::directional(DirectionalLight {
                direction: Vector3::new(-1.0, -1.0, -0.5),
                color: Vector3::ONE,
                intensity: 1.0,
            }),
        )?;

        self.light = Some(light_entity);

        self.scene.set_ambient_light(Vector3::ONE, 0.2);

        let config = ShadowMapConfig::new(2048)
            .with_extent(25.0)
            .with_distance(50.0)
            .with_clip_planes(0.1, 100.0)
            .with_bias(0.0005)
            .with_normal_bias(0.005)
            .with_pcf_radius(1);

        let shadow_map = ShadowMap::new(&mut ctx, config)?;

        self.scene.set_shadow_map(shadow_map);

        self.scene.set_shadow_target(Vector3::ZERO);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.elapsed += delta_time;

        if let Some(light) = self.light {
            let angle = self.elapsed * 0.25;

            self.scene.set_light(
                light,
                LightComponent::directional(DirectionalLight {
                    direction: Vector3::new(angle.cos(), -1.0, angle.sin()),
                    color: Vector3::ONE,
                    intensity: 1.0,
                }),
            )?;
        }

        let mut ctx = window.render_context();

        self.scene.render(&mut ctx)
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();

        self.scene.clear();

        if let Some(mut shadow_map) = self.scene.remove_shadow_map()
            && let Err(error) = shadow_map.destroy(&mut ctx)
        {
            eprintln!("Shadow map cleanup failed: {error}");
        }

        if let Some(model) = self.cube.take()
            && let Err(error) = ctx.delete_model(model)
        {
            eprintln!("Cube cleanup failed: {error}");
        }

        if let Some(model) = self.floor.take()
            && let Err(error) = ctx.delete_model(model)
        {
            eprintln!("Floor cleanup failed: {error}");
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
            title: "Iron Engine - Shadow Mapping".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        ShadowMappingExample::new(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
