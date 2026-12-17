use engine::{
    Camera, CameraController, CursorMode, DirectionalLight, Engine, EngineError, EngineResult,
    EntityId, FpsCameraController, Key, LightComponent, ModelId, PointLight, Scene, ShaderId,
    SpotLight, Transform, Vector3, Window, WindowConfig, WindowHandler,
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

struct SceneWindow {
    scene: Scene,
    shader: Option<ShaderId>,
    model: Option<ModelId>,
    camera: Camera,
    controller: FpsCameraController,
    camera_entity: Option<EntityId>,
    village_entity: Option<EntityId>,
    point_light_entity: Option<EntityId>,
    spot_light_entity: Option<EntityId>,
    rows: Vec<EntityId>,
    houses: Vec<EntityId>,
    rotate_village: bool,
    rotate_rows: bool,
    rotate_houses: bool,
    elapsed_time: f32,
}

impl Default for SceneWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 15.0, 24.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        Self {
            scene: Scene::with_name("Village"),
            shader: None,
            model: None,
            camera,
            controller,
            camera_entity: None,
            village_entity: None,
            point_light_entity: None,
            spot_light_entity: None,
            rows: Vec::new(),
            houses: Vec::new(),
            rotate_village: false,
            rotate_rows: false,
            rotate_houses: false,
            elapsed_time: 0.0,
        }
    }
}

impl SceneWindow {
    fn create_scene(&mut self, model: ModelId) -> EngineResult<()> {
        self.scene.set_ambient_light(Vector3::ONE, 0.15);

        let camera = self.scene.create_entity("Main Camera");

        self.scene.set_camera(camera, self.camera.clone())?;

        self.scene.set_active_camera(camera)?;

        self.camera_entity = Some(camera);

        let sun = self.scene.create_entity("Sun");

        self.scene.set_light(
            sun,
            LightComponent::directional(DirectionalLight {
                direction: Vector3::new(-0.5, -1.0, -0.3),
                color: Vector3::new(1.0, 0.95, 0.85),
                intensity: 0.8,
            }),
        )?;

        let point = self.scene.create_entity("Point Light");

        self.scene.set_light(
            point,
            LightComponent::point(PointLight {
                position: Vector3::ZERO,
                color: Vector3::new(1.0, 0.7, 0.4),
                intensity: 2.0,
                ..PointLight::default()
            }),
        )?;

        self.scene
            .set_transform(point, Transform::from_position(Vector3::new(0.0, 4.0, 0.0)))?;

        self.point_light_entity = Some(point);

        let spot = self.scene.create_entity("Flashlight");

        self.scene.set_light(
            spot,
            LightComponent::spot(SpotLight {
                position: Vector3::ZERO,
                direction: Vector3::FORWARD,
                intensity: 2.0,
                ..SpotLight::default()
            }),
        )?;

        self.scene.set_parent(spot, Some(camera))?;

        self.scene
            .entity_mut(spot)
            .ok_or(EngineError::InvalidEntity)?
            .set_enabled(false);

        self.spot_light_entity = Some(spot);

        let village = self.scene.create_entity("Village");

        self.village_entity = Some(village);

        for z in -2..=2 {
            let row = self.scene.create_entity(format!("Row {}", z + 3));

            self.scene.set_parent(row, Some(village))?;

            self.scene.set_transform(
                row,
                Transform::from_position(Vector3::new(0.0, 0.0, z as f32 * 4.0)),
            )?;

            self.rows.push(row);

            for x in -2..=2 {
                let house = self
                    .scene
                    .create_entity(format!("House {}-{}", z + 3, x + 3,));

                self.scene.set_parent(house, Some(row))?;

                self.scene.set_transform(
                    house,
                    Transform::from_position(Vector3::new(x as f32 * 4.0, 0.0, 0.0)),
                )?;

                self.scene.set_model(house, model)?;

                self.houses.push(house);
            }
        }

        self.scene.update_world_transforms()?;

        println!("Scene: {}", self.scene.name());
        println!("Entities: {}", self.scene.entity_count());
        println!("Rows: {}", self.rows.len());
        println!("Houses: {}", self.houses.len());

        Ok(())
    }

    fn update_camera(&mut self) -> EngineResult<()> {
        let id = self.camera_entity.ok_or(EngineError::SceneCameraNotFound)?;

        self.scene.set_transform(
            id,
            Transform::new(self.camera.position(), self.camera.rotation(), Vector3::ONE),
        )?;

        Ok(())
    }

    fn reset_camera(&mut self) {
        self.camera.set_position(Vector3::new(0.0, 15.0, 24.0));

        self.camera.look_at(Vector3::ZERO, Vector3::UP);

        self.controller.sync_from_camera(&self.camera);
    }

    fn update_scene(&mut self, delta_time: f32) -> EngineResult<()> {
        self.elapsed_time += delta_time;

        if self.rotate_village {
            let id = self.village_entity.ok_or(EngineError::InvalidEntity)?;

            self.scene
                .entity_mut(id)
                .ok_or(EngineError::InvalidEntity)?
                .transform_mut()
                .local_mut()
                .rotate_y(delta_time * 0.3);
        }

        if self.rotate_rows {
            for &id in &self.rows {
                self.scene
                    .entity_mut(id)
                    .ok_or(EngineError::InvalidEntity)?
                    .transform_mut()
                    .local_mut()
                    .rotate_y(delta_time * 0.5);
            }
        }

        if self.rotate_houses {
            for &id in &self.houses {
                self.scene
                    .entity_mut(id)
                    .ok_or(EngineError::InvalidEntity)?
                    .transform_mut()
                    .local_mut()
                    .rotate_y(delta_time);
            }
        }

        if let Some(id) = self.point_light_entity {
            let angle = self.elapsed_time * 0.4;

            self.scene.set_transform(
                id,
                Transform::from_position(Vector3::new(angle.cos() * 8.0, 4.0, angle.sin() * 8.0)),
            )?;
        }

        self.update_camera()?;

        Ok(())
    }

    fn print_hierarchy(&self) {
        let mut stack: Vec<(EntityId, usize)> = self
            .scene
            .root_entities()
            .map(|entity| (entity.id(), 0))
            .collect();

        stack.reverse();

        println!("Scene: {}", self.scene.name());

        while let Some((id, depth)) = stack.pop() {
            let Some(entity) = self.scene.entity(id) else {
                continue;
            };

            println!(
                "{}{} [{}]",
                "  ".repeat(depth),
                entity.name(),
                entity.id().index(),
            );

            stack.extend(
                entity
                    .children()
                    .iter()
                    .rev()
                    .map(|&child| (child, depth + 1)),
            );
        }
    }
}

impl WindowHandler for SceneWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let model = {
            let mut ctx = window.render_context();

            let shader = ctx.load_shader_asset(VERTEX_SHADER, FRAGMENT_SHADER)?;

            let model = ctx.load_model_asset(MODEL_PATH, shader)?;

            self.shader = Some(shader);
            self.model = Some(model);

            model
        };

        self.create_scene(model)?;

        self.print_hierarchy();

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
            self.rotate_village = !self.rotate_village;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.rotate_rows = !self.rotate_rows;
        }

        if window.input().is_key_pressed(Key::F3) {
            self.rotate_houses = !self.rotate_houses;
        }

        if window.input().is_key_pressed(Key::F4) {
            self.reset_camera();
        }

        if window.input().is_key_pressed(Key::F5) {
            if let Some(id) = self.village_entity {
                let entity = self
                    .scene
                    .entity_mut(id)
                    .ok_or(EngineError::InvalidEntity)?;

                entity.set_enabled(!entity.is_enabled());
            }
        }

        if window.input().is_key_pressed(Key::F6) {
            if let Some(id) = self.spot_light_entity {
                let entity = self
                    .scene
                    .entity_mut(id)
                    .ok_or(EngineError::InvalidEntity)?;

                entity.set_enabled(!entity.is_enabled());
            }
        }

        if window.input().is_key_pressed(Key::F7) {
            self.print_hierarchy();
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        self.update_scene(delta_time)?;

        let mut ctx = window.render_context();

        self.scene.render(&mut ctx)?;

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Scene".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        SceneWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
