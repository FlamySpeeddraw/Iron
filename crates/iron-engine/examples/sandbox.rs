use std::{path::PathBuf, time::Instant};

use engine::{
    Camera, CameraController, DirectionalLight, Engine, EngineResult, EntityId,
    FpsCameraController, Key, LightComponent, ModelData, ModelId, ModelMeshData, ModelVertex,
    Scene, ShaderId, Transform, VSync, Vector2, Vector3, Window, WindowConfig, WindowHandler,
};

const GRID_SIZE: usize = 100;
const SPACING: f32 = 4.0;

fn asset_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(path)
}

fn create_cube_data() -> ModelData {
    let faces = [
        (Vector3::X, Vector3::Y, Vector3::Z),
        (Vector3::NEG_X, Vector3::Y, Vector3::NEG_Z),
        (Vector3::Y, Vector3::Z, Vector3::X),
        (Vector3::NEG_Y, Vector3::Z, Vector3::NEG_X),
        (Vector3::Z, Vector3::X, Vector3::Y),
        (Vector3::NEG_Z, Vector3::X, Vector3::NEG_Y),
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    for (normal, tangent, bitangent) in faces {
        let base = vertices.len() as u32;

        let center = normal * 0.5;
        let tangent = tangent * 0.5;
        let bitangent = bitangent * 0.5;

        let positions = [
            center - tangent - bitangent,
            center + tangent - bitangent,
            center + tangent + bitangent,
            center - tangent + bitangent,
        ];

        let tex_coords = [
            Vector2::new(0.0, 0.0),
            Vector2::new(1.0, 0.0),
            Vector2::new(1.0, 1.0),
            Vector2::new(0.0, 1.0),
        ];

        for index in 0..4 {
            vertices.push(ModelVertex {
                position: positions[index],
                normal,
                tex_coord: tex_coords[index],
            });
        }

        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    ModelData {
        source: PathBuf::from("procedural_cube"),
        meshes: vec![ModelMeshData {
            name: String::from("Cube"),
            vertices,
            indices,
            material_index: None,
        }],
        materials: Vec::new(),
    }
}

struct FrustumCullingExample {
    scene: Scene,
    camera: Camera,
    camera_entity: Option<EntityId>,
    controller: FpsCameraController,
    shader: Option<ShaderId>,
    model: Option<ModelId>,
    elapsed: f32,
    frames: u32,
    render_time: f64,
}

impl FrustumCullingExample {
    fn new() -> Self {
        Self {
            scene: Scene::with_name("Frustum Culling"),
            camera: Camera::default(),
            camera_entity: None,
            controller: FpsCameraController::default(),
            shader: None,
            model: None,
            elapsed: 0.0,
            frames: 0,
            render_time: 0.0,
        }
    }

    fn initialize_camera(&mut self) -> EngineResult<()> {
        self.camera.set_position(Vector3::new(0.0, 8.0, 20.0));

        self.camera
            .look_at(Vector3::new(0.0, 0.0, -40.0), Vector3::UP);

        let mut config = self.controller.config();

        config.movement_speed = 30.0;

        self.controller.set_config(config);
        self.controller.sync_from_camera(&self.camera);

        let entity = self.scene.create_entity("Camera");

        self.scene.set_camera(entity, self.camera.clone())?;
        self.scene.set_active_camera(entity)?;

        self.camera_entity = Some(entity);

        Ok(())
    }

    fn initialize_lighting(&mut self) -> EngineResult<()> {
        self.scene.set_ambient_light(Vector3::ONE, 0.2);

        let entity = self.scene.create_entity("Directional Light");

        self.scene.set_light(
            entity,
            LightComponent::Directional(DirectionalLight {
                direction: Vector3::new(-0.5, -1.0, -0.5),
                color: Vector3::ONE,
                intensity: 3.0,
            }),
        )?;

        self.scene.set_shadows_enabled(false);
        self.scene.set_ibl_enabled(false);

        Ok(())
    }

    fn initialize_models(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let shader = ctx.create_shader_from_files(
            asset_path("shaders/pbr.vert.glsl"),
            asset_path("shaders/pbr.frag.glsl"),
        )?;

        self.shader = Some(shader);

        let data = create_cube_data();
        let model = ctx.create_pbr_model(&data, shader)?;

        self.model = Some(model);

        let offset = (GRID_SIZE - 1) as f32 * SPACING * 0.5;

        for row in 0..GRID_SIZE {
            for column in 0..GRID_SIZE {
                let position = Vector3::new(
                    column as f32 * SPACING - offset,
                    0.0,
                    -(row as f32) * SPACING,
                );

                let entity = self.scene.create_entity(format!("Cube {row}:{column}"));

                self.scene
                    .set_transform(entity, Transform::from_position(position))?;

                self.scene.set_model(entity, model)?;
            }
        }

        Ok(())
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

    fn update_statistics(&mut self, delta_time: f32, render_time: f64) {
        self.elapsed += delta_time;
        self.frames += 1;
        self.render_time += render_time;

        if self.elapsed < 1.0 {
            return;
        }

        let stats = self.scene.culling_stats();

        let fps = self.frames as f32 / self.elapsed;
        let average_render_time = self.render_time / f64::from(self.frames);

        println!(
            "Culling: {} | FPS: {:.1} | CPU render: {:.3} ms | Models: {}/{} | Culled: {} ({:.1}%) | Draw calls saved: {}",
            self.scene.frustum_culling_enabled(),
            fps,
            average_render_time,
            stats.rendered_models,
            stats.tested_models,
            stats.culled_models,
            stats.culling_percentage(),
            stats.saved_draw_calls,
        );

        self.elapsed = 0.0;
        self.frames = 0;
        self.render_time = 0.0;
    }
}

impl WindowHandler for FrustumCullingExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        self.initialize_camera()?;
        self.initialize_lighting()?;
        self.initialize_models(window)?;

        println!("F1: Toggle frustum culling");
        println!("Escape: Close window");

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        if window.input().is_key_pressed(Key::F1) {
            self.scene.toggle_frustum_culling();

            self.elapsed = 0.0;
            self.frames = 0;
            self.render_time = 0.0;
        }

        if window.input().is_key_pressed(Key::Escape) {
            window.close();
        }

        self.update_camera(window, delta_time)?;

        let start = Instant::now();

        {
            let mut ctx = window.render_context();

            self.scene.render(&mut ctx)?;
        }

        let render_time = start.elapsed().as_secs_f64() * 1000.0;

        self.update_statistics(delta_time, render_time);

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        self.scene.clear();

        let mut ctx = window.render_context();

        if let Some(model) = self.model.take()
            && let Err(error) = ctx.delete_model(model)
        {
            eprintln!("{error}");
        }

        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("{error}");
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Frustum Culling".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            vsync: VSync::Disabled,
            ..Default::default()
        },
        FrustumCullingExample::new(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
