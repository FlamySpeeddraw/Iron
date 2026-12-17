use engine::{
    Camera, CameraController, CubemapFace, CubemapId, CursorMode, DirectionalLight, Engine,
    EngineError, EngineResult, EntityId, FpsCameraController, Key, LightComponent, Scene, Skybox,
    TextureConfig, TextureFormat, Transform, Vector3, Window, WindowConfig, WindowHandler,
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

const CUBEMAP_SIZE: u32 = 512;

fn face_direction(face: CubemapFace, u: f32, v: f32) -> Vector3 {
    let direction = match face {
        CubemapFace::PositiveX => Vector3::new(1.0, -v, -u),

        CubemapFace::NegativeX => Vector3::new(-1.0, -v, u),

        CubemapFace::PositiveY => Vector3::new(u, 1.0, v),

        CubemapFace::NegativeY => Vector3::new(u, -1.0, -v),

        CubemapFace::PositiveZ => Vector3::new(u, -v, 1.0),

        CubemapFace::NegativeZ => Vector3::new(-u, -v, -1.0),
    };

    direction.normalized()
}

fn sky_color(direction: Vector3) -> Vector3 {
    let horizon = Vector3::new(0.72, 0.84, 0.95);

    let zenith = Vector3::new(0.06, 0.25, 0.65);

    let ground = Vector3::new(0.20, 0.26, 0.18);

    let sun_direction = Vector3::new(0.5, 1.0, -0.3).normalized();

    let mut color = if direction.y >= 0.0 {
        horizon.lerp(zenith, direction.y.powf(0.55))
    } else {
        horizon.lerp(ground, (-direction.y).powf(0.35))
    };

    let alignment = direction.dot(sun_direction).max(0.0);

    let glow = alignment.powf(48.0) * 0.4;
    let sun = alignment.powf(4096.0);

    color += Vector3::new(1.0, 0.7, 0.3) * glow;

    color += Vector3::new(1.0, 0.95, 0.8) * sun;

    color
}

fn generate_cubemap(size: u32) -> [Vec<u8>; 6] {
    std::array::from_fn(|index| {
        let face = CubemapFace::ALL[index];

        let mut pixels = Vec::with_capacity(size as usize * size as usize * 4);

        for y in 0..size {
            for x in 0..size {
                let u = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;

                let v = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;

                let direction = face_direction(face, u, v);

                let color = sky_color(direction);

                pixels.extend_from_slice(&[
                    (color.x.clamp(0.0, 1.0) * 255.0) as u8,
                    (color.y.clamp(0.0, 1.0) * 255.0) as u8,
                    (color.z.clamp(0.0, 1.0) * 255.0) as u8,
                    255,
                ]);
            }
        }

        pixels
    })
}

struct SkyboxWindow {
    scene: Scene,
    camera: Camera,
    controller: FpsCameraController,
    camera_entity: Option<EntityId>,
    village_entity: Option<EntityId>,
    cubemap: Option<CubemapId>,
    skybox_enabled: bool,
    rotating: bool,
}

impl Default for SkyboxWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 8.0, 18.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        Self {
            scene: Scene::with_name("Skybox Scene"),
            camera,
            controller,
            camera_entity: None,
            village_entity: None,
            cubemap: None,
            skybox_enabled: true,
            rotating: false,
        }
    }
}

impl SkyboxWindow {
    fn reset_camera(&mut self) {
        self.camera.set_position(Vector3::new(0.0, 8.0, 18.0));

        self.camera.look_at(Vector3::ZERO, Vector3::UP);

        self.controller.sync_from_camera(&self.camera);
    }

    fn toggle_skybox(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        if self.skybox_enabled {
            if let Some(skybox) = self.scene.remove_skybox() {
                skybox.destroy(&mut ctx)?;
            }

            self.skybox_enabled = false;
        } else {
            let cubemap = self.cubemap.ok_or(EngineError::InvalidGraphicsResource)?;

            let skybox = Skybox::new(&mut ctx, cubemap)?;

            self.scene.set_skybox(skybox);

            self.skybox_enabled = true;
        }

        Ok(())
    }
}

impl WindowHandler for SkyboxWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let faces = generate_cubemap(CUBEMAP_SIZE);

        let data = std::array::from_fn(|index| faces[index].as_slice());

        let mut ctx = window.render_context();

        let cubemap = ctx.create_cubemap(
            CUBEMAP_SIZE,
            TextureFormat::Rgba8,
            data,
            TextureConfig::cubemap(),
        )?;

        self.cubemap = Some(cubemap);

        let skybox = Skybox::new(&mut ctx, cubemap)?;

        self.scene.set_skybox(skybox);

        let shader = ctx.load_shader_asset(VERTEX_SHADER, FRAGMENT_SHADER)?;

        let model = ctx.load_model_asset(MODEL_PATH, shader)?;

        let camera_entity = self.scene.create_entity("Main Camera");

        self.scene.set_camera(camera_entity, self.camera.clone())?;

        self.scene.set_active_camera(camera_entity)?;

        self.camera_entity = Some(camera_entity);

        self.scene.set_ambient_light(Vector3::ONE, 0.25);

        let sun = self.scene.create_entity("Sun");

        self.scene.set_light(
            sun,
            LightComponent::directional(DirectionalLight {
                direction: Vector3::new(-0.5, -1.0, 0.3),
                color: Vector3::new(1.0, 0.95, 0.85),
                intensity: 1.0,
            }),
        )?;

        let village = self.scene.create_entity("Village");

        self.village_entity = Some(village);

        for z in -2..=2 {
            for x in -2..=2 {
                let house = self.scene.create_entity(format!("House {} {}", x, z));

                self.scene.set_parent(house, Some(village))?;

                self.scene.set_transform(
                    house,
                    Transform::from_position(Vector3::new(x as f32 * 4.0, 0.0, z as f32 * 4.0)),
                )?;

                self.scene.set_model(house, model)?;
            }
        }

        println!(
            "Cubemap size: {}x{}",
            ctx.cubemap_size(cubemap)?,
            ctx.cubemap_size(cubemap)?,
        );

        println!("Maximum cubemap size: {}", ctx.max_cubemap_size(),);

        println!("Cubemap format: {:?}", ctx.cubemap_format(cubemap)?,);

        println!("Scene entities: {}", self.scene.entity_count(),);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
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
            self.toggle_skybox(window)?;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.reset_camera();
        }

        if window.input().is_key_pressed(Key::F3) {
            if let Some(id) = self.village_entity {
                let entity = self
                    .scene
                    .entity_mut(id)
                    .ok_or(EngineError::InvalidEntity)?;

                entity.set_enabled(!entity.is_enabled());
            }
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.rotating {
            if let Some(id) = self.village_entity {
                self.scene
                    .entity_mut(id)
                    .ok_or(EngineError::InvalidEntity)?
                    .transform_mut()
                    .local_mut()
                    .rotate_y(delta_time * 0.3);
            }
        }

        let camera_entity = self.camera_entity.ok_or(EngineError::SceneCameraNotFound)?;

        self.scene.set_transform(
            camera_entity,
            Transform::new(self.camera.position(), self.camera.rotation(), Vector3::ONE),
        )?;

        let mut ctx = window.render_context();

        self.scene.render(&mut ctx)?;

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Skybox".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        SkyboxWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
