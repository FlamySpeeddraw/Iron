use engine::{
    Camera, CameraController, CursorMode, DirectionalLight, Engine, EngineError, EngineResult,
    FpsCameraController, Key, LightAttenuation, ModelData, ModelId, PointLight, ShaderId,
    SpotLight, Transform, Vector3, Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/lighting.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/lighting.frag.glsl");

const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models/demo.obj",);

struct ModelWindow {
    shader: Option<ShaderId>,
    model: Option<ModelId>,
    camera: Camera,
    controller: FpsCameraController,
    transforms: Vec<Transform>,
    directional_light: DirectionalLight,
    point_light: PointLight,
    spot_light: SpotLight,
    rotating: bool,
    elapsed_time: f32,
}

impl Default for ModelWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 10.0, 16.0));

        camera.look_at(Vector3::new(0.0, 1.0, 0.0), Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        let mut transforms = Vec::new();

        for z in -1..=1 {
            for x in -1..=1 {
                transforms.push(Transform::from_position(Vector3::new(
                    x as f32 * 4.0,
                    0.0,
                    z as f32 * 4.0,
                )));
            }
        }

        Self {
            shader: None,
            model: None,
            camera,
            controller,
            transforms,
            directional_light: DirectionalLight {
                direction: Vector3::new(-0.5, -1.0, -0.3),
                color: Vector3::new(1.0, 0.95, 0.85),
                intensity: 0.8,
            },
            point_light: PointLight {
                position: Vector3::new(0.0, 4.0, 0.0),
                color: Vector3::new(1.0, 0.7, 0.4),
                intensity: 1.5,
                attenuation: LightAttenuation::default(),
            },
            spot_light: SpotLight {
                intensity: 0.0,
                ..SpotLight::default()
            },
            rotating: false,
            elapsed_time: 0.0,
        }
    }
}

impl WindowHandler for ModelWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        let data = ModelData::load_obj(MODEL_PATH)?;

        println!("Model: {}", data.source.display());
        println!("Meshes: {}", data.mesh_count());
        println!("Vertices: {}", data.vertex_count());
        println!("Indices: {}", data.index_count());
        println!("Triangles: {}", data.triangle_count());
        println!("Materials: {}", data.material_count());

        let model = ctx.create_model(&data, shader)?;

        println!("GPU meshes: {}", ctx.model_mesh_count(model)?,);

        println!("GPU materials: {}", ctx.model_material_count(model)?,);

        println!("GPU textures: {}", ctx.model_texture_count(model)?,);

        ctx.set_uniform_vec3(shader, "uAmbientColor", [1.0, 1.0, 1.0])?;

        ctx.set_uniform_float(shader, "uAmbientIntensity", 0.15)?;

        self.shader = Some(shader);
        self.model = Some(model);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let model = self.model.ok_or(EngineError::InvalidGraphicsResource)?;

        let delta_time = delta_time.min(0.1);

        self.elapsed_time += delta_time;

        if window.input().is_key_pressed(Key::Escape) {
            window.close();
            return Ok(());
        }

        if window.input().is_key_pressed(Key::Tab) {
            let mode = match window.cursor_mode() {
                CursorMode::Disabled => CursorMode::Normal,
                _ => CursorMode::Disabled,
            };

            window.set_cursor_mode(mode);
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if window.input().is_key_pressed(Key::F1) {
            self.camera.set_position(Vector3::new(0.0, 10.0, 16.0));

            self.camera
                .look_at(Vector3::new(0.0, 1.0, 0.0), Vector3::UP);

            self.controller.sync_from_camera(&self.camera);
        }

        if window.input().is_key_pressed(Key::F2) {
            self.spot_light.intensity = if self.spot_light.intensity > 0.0 {
                0.0
            } else {
                2.0
            };
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.rotating {
            for transform in &mut self.transforms {
                transform.rotate_y(delta_time * 0.5);
            }
        }

        let angle = self.elapsed_time * 0.4;

        self.point_light.position = Vector3::new(angle.cos() * 6.0, 4.0, angle.sin() * 6.0);

        self.spot_light.position = self.camera.position();

        self.spot_light.direction = self.camera.forward();

        let mut ctx = window.render_context();

        if !self.camera.set_aspect_ratio(ctx.aspect_ratio()) {
            return Ok(());
        }

        ctx.set_uniform_mat4(shader, "uView", self.camera.view_matrix().to_array())?;

        ctx.set_uniform_mat4(
            shader,
            "uProjection",
            self.camera.projection_matrix().to_array(),
        )?;

        ctx.set_uniform_vec3(shader, "uCameraPosition", self.camera.position().to_array())?;

        ctx.set_uniform_directional_light(shader, "uDirectionalLight", &self.directional_light)?;

        ctx.set_uniform_point_light(shader, "uPointLight", &self.point_light)?;

        ctx.set_uniform_spot_light(shader, "uSpotLight", &self.spot_light)?;

        for transform in &self.transforms {
            let normal_matrix = transform
                .try_normal_matrix()
                .ok_or(EngineError::InvalidNormalMatrix)?;

            ctx.set_uniform_mat4(shader, "uModel", transform.to_matrix().to_array())?;

            ctx.set_uniform_mat3(shader, "uNormalMatrix", normal_matrix.to_array())?;

            ctx.draw_model(model)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Model loader".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        ModelWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
