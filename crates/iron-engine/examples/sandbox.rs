use engine::{
    Camera, CameraController, CursorMode, DirectionalLight, Engine, EngineError, EngineResult,
    FpsCameraController, Key, ModelId, PointLight, ShaderId, SpotLight, Transform, Vector3, Window,
    WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/shaders/lighting.vert.glsl",
);

const FRAGMENT_SHADER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/shaders/lighting.frag.glsl",
);

const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models/demo.obj",);

struct SceneObject {
    model: ModelId,
    transform: Transform,
}

struct AssetWindow {
    shader: Option<ShaderId>,
    objects: Vec<SceneObject>,
    camera: Camera,
    controller: FpsCameraController,
    directional_light: DirectionalLight,
    point_light: PointLight,
    spot_light: SpotLight,
    rotating: bool,
}

impl Default for AssetWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 15.0, 24.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        Self {
            shader: None,
            objects: Vec::new(),
            camera,
            controller,
            directional_light: DirectionalLight {
                direction: Vector3::new(-0.5, -1.0, -0.3),
                color: Vector3::new(1.0, 0.95, 0.85),
                intensity: 0.8,
            },
            point_light: PointLight {
                intensity: 0.0,
                ..PointLight::default()
            },
            spot_light: SpotLight {
                intensity: 0.0,
                ..SpotLight::default()
            },
            rotating: false,
        }
    }
}

impl AssetWindow {
    fn add_object(&mut self, window: &mut Window) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let mut ctx = window.render_context();

        let model = ctx.load_model_asset(MODEL_PATH, shader)?;

        let index = self.objects.len();

        let x = (index % 5) as f32 - 2.0;
        let z = (index / 5) as f32 - 2.0;

        let transform = Transform::from_position(Vector3::new(x * 4.0, 0.0, z * 4.0));

        self.objects.push(SceneObject { model, transform });

        Ok(())
    }

    fn remove_object(&mut self, window: &mut Window) -> EngineResult<()> {
        let Some(object) = self.objects.last() else {
            return Ok(());
        };

        let model = object.model;

        let mut ctx = window.render_context();

        ctx.release_model_asset(model)?;

        self.objects.pop();

        Ok(())
    }

    fn print_statistics(&self, window: &mut Window) -> EngineResult<()> {
        let ctx = window.render_context();

        let statistics = ctx.asset_statistics();

        println!("-----------------------------");
        println!("Objects: {}", self.objects.len());
        println!("Shader assets: {}", statistics.shaders);
        println!("Texture assets: {}", statistics.textures);
        println!("Sampler assets: {}", statistics.samplers);
        println!("Model assets: {}", statistics.models);
        println!("Total assets: {}", statistics.total_assets(),);
        println!("Total references: {}", statistics.total_references(),);
        println!("Shared references: {}", statistics.shared_references(),);

        if let Some(object) = self.objects.first() {
            println!(
                "Model references: {}",
                ctx.model_asset_references(object.model)?,
            );

            println!("Model meshes: {}", ctx.model_mesh_count(object.model)?,);

            println!(
                "Model materials: {}",
                ctx.model_material_count(object.model)?,
            );

            println!("Model textures: {}", ctx.model_texture_count(object.model)?,);
        }

        Ok(())
    }
}

impl WindowHandler for AssetWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        {
            let mut ctx = window.render_context();

            let shader = ctx.load_shader_asset(VERTEX_SHADER, FRAGMENT_SHADER)?;

            let duplicate_shader = ctx.load_shader_asset(VERTEX_SHADER, FRAGMENT_SHADER)?;

            assert_eq!(shader, duplicate_shader);

            assert_eq!(ctx.shader_asset_references(shader)?, 2,);

            ctx.release_shader_asset(duplicate_shader)?;

            assert_eq!(ctx.shader_asset_references(shader)?, 1,);

            ctx.set_uniform_vec3(shader, "uAmbientColor", [1.0, 1.0, 1.0])?;

            ctx.set_uniform_float(shader, "uAmbientIntensity", 0.15)?;

            self.shader = Some(shader);
        }

        for _ in 0..25 {
            self.add_object(window)?;
        }

        if let Some(first) = self.objects.first() {
            assert!(
                self.objects
                    .iter()
                    .all(|object| { object.model == first.model })
            );
        }

        self.print_statistics(window)?;

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let delta_time = delta_time.min(0.1);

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

        if window.input().is_key_pressed(Key::F1) {
            self.add_object(window)?;
            self.print_statistics(window)?;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.remove_object(window)?;
            self.print_statistics(window)?;
        }

        if window.input().is_key_pressed(Key::F3) {
            while !self.objects.is_empty() {
                self.remove_object(window)?;
            }

            self.print_statistics(window)?;
        }

        if window.input().is_key_pressed(Key::F4) {
            self.print_statistics(window)?;
        }

        if window.input().is_key_pressed(Key::F5) {
            self.camera.set_position(Vector3::new(0.0, 15.0, 24.0));

            self.camera.look_at(Vector3::ZERO, Vector3::UP);

            self.controller.sync_from_camera(&self.camera);
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.rotating {
            for object in &mut self.objects {
                object.transform.rotate_y(delta_time * 0.5);
            }
        }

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

        for object in &self.objects {
            let normal_matrix = object
                .transform
                .try_normal_matrix()
                .ok_or(EngineError::InvalidNormalMatrix)?;

            ctx.set_uniform_mat4(shader, "uModel", object.transform.to_matrix().to_array())?;

            ctx.set_uniform_mat3(shader, "uNormalMatrix", normal_matrix.to_array())?;

            ctx.draw_model(object.model)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Asset Manager".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        AssetWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
