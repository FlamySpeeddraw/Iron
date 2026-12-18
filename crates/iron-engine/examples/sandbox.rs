use engine::{
    Camera, CameraClearMode, CameraController, CameraView, CursorMode, DirectionalLight, Engine,
    EngineError, EngineResult, EntityId, FpsCameraController, Key, LightComponent,
    MultiCameraRenderer, Projection, Scene, Transform, Vector3, ViewportLayout, Window,
    WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/lighting.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/lighting.frag.glsl");

const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models/demo.obj");

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Fullscreen,

    SplitScreen,

    #[default]
    PictureInPicture,
}

struct MultiCameraWindow {
    scene: Scene,
    renderer: MultiCameraRenderer,
    views: Vec<CameraView<EntityId>>,
    main_entity: Option<EntityId>,
    secondary_entity: Option<EntityId>,
    main_camera: Camera,
    secondary_camera: Camera,
    controller: FpsCameraController,
    mode: ViewMode,
    secondary_height: f32,
}

impl Default for MultiCameraWindow {
    fn default() -> Self {
        let mut main_camera = Camera::default();

        main_camera.set_position(Vector3::new(0.0, 3.0, 12.0));

        main_camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut secondary_camera = Camera::default();

        secondary_camera.set_projection(Projection::Orthographic {
            height: 18.0,
            near: 0.1,
            far: 100.0,
        });

        secondary_camera.set_position(Vector3::new(0.0, 20.0, 0.0));

        secondary_camera.look_at(Vector3::ZERO, Vector3::FORWARD);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&main_camera);

        Self {
            scene: Scene::with_name("Multi Camera Scene"),
            renderer: MultiCameraRenderer::new(),
            views: Vec::new(),
            main_entity: None,
            secondary_entity: None,
            main_camera,
            secondary_camera,
            controller,
            mode: ViewMode::PictureInPicture,
            secondary_height: 18.0,
        }
    }
}

impl MultiCameraWindow {
    fn rebuild_views(&mut self) -> EngineResult<()> {
        let main = self.main_entity.ok_or(EngineError::InvalidEntity)?;

        let secondary = self.secondary_entity.ok_or(EngineError::InvalidEntity)?;

        let (main_layout, secondary_layout) = match self.mode {
            ViewMode::Fullscreen => (ViewportLayout::fullscreen(), ViewportLayout::fullscreen()),

            ViewMode::SplitScreen => (ViewportLayout::left_half(), ViewportLayout::right_half()),

            ViewMode::PictureInPicture => (
                ViewportLayout::fullscreen(),
                ViewportLayout::bottom_right(0.3, 0.3, 16),
            ),
        };

        self.views.clear();

        self.views.push(
            CameraView::new(main, main_layout)
                .with_order(0)
                .with_clear_mode(CameraClearMode::ColorDepth([0.06, 0.09, 0.14, 1.0])),
        );

        self.views.push(
            CameraView::new(secondary, secondary_layout)
                .with_order(1)
                .with_enabled(self.mode != ViewMode::Fullscreen)
                .with_clear_mode(CameraClearMode::ColorDepth([0.12, 0.16, 0.12, 1.0])),
        );

        Ok(())
    }

    fn set_mode(&mut self, mode: ViewMode) -> EngineResult<()> {
        if self.mode != mode {
            self.mode = mode;

            self.rebuild_views()?;

            println!("View mode: {:?}", self.mode);
        }

        Ok(())
    }

    fn reset_main_camera(&mut self) {
        self.main_camera.set_position(Vector3::new(0.0, 3.0, 12.0));

        self.main_camera.look_at(Vector3::ZERO, Vector3::UP);

        self.controller.sync_from_camera(&self.main_camera);
    }

    fn update_secondary_projection(&mut self) {
        self.secondary_camera
            .set_projection(Projection::Orthographic {
                height: self.secondary_height,
                near: 0.1,
                far: 100.0,
            });
    }

    fn sync_cameras(&mut self) -> EngineResult<()> {
        let main = self.main_entity.ok_or(EngineError::InvalidEntity)?;

        let secondary = self.secondary_entity.ok_or(EngineError::InvalidEntity)?;

        self.scene.set_transform(
            main,
            Transform::new(
                self.main_camera.position(),
                self.main_camera.rotation(),
                Vector3::ONE,
            ),
        )?;

        self.scene.set_transform(
            secondary,
            Transform::new(
                self.secondary_camera.position(),
                self.secondary_camera.rotation(),
                Vector3::ONE,
            ),
        )?;

        self.scene.set_camera(main, self.main_camera.clone())?;

        self.scene
            .set_camera(secondary, self.secondary_camera.clone())?;

        Ok(())
    }
}

impl WindowHandler for MultiCameraWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let model = {
            let mut ctx = window.render_context();

            let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

            ctx.load_model(MODEL_PATH, shader)?
        };

        self.scene.set_ambient_light(Vector3::ONE, 0.25);

        let sun = self.scene.create_entity("Sun");

        self.scene.set_light(
            sun,
            LightComponent::directional(DirectionalLight {
                direction: Vector3::new(-1.0, -2.0, -1.0).normalized(),
                color: Vector3::ONE,
                intensity: 1.0,
            }),
        )?;

        for z in -2..=2 {
            for x in -2..=2 {
                let entity = self.scene.create_entity(format!("House {} {}", x, z));

                self.scene.set_transform(
                    entity,
                    Transform::from_position(Vector3::new(x as f32 * 3.0, 0.0, z as f32 * 3.0)),
                )?;

                self.scene.set_model(entity, model)?;
            }
        }

        let main = self.scene.create_entity("Main Camera");

        let secondary = self.scene.create_entity("Secondary Camera");

        self.main_entity = Some(main);
        self.secondary_entity = Some(secondary);

        self.sync_cameras()?;

        self.scene.set_active_camera(main)?;

        self.rebuild_views()?;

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
            self.set_mode(ViewMode::Fullscreen)?;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.set_mode(ViewMode::SplitScreen)?;
        }

        if window.input().is_key_pressed(Key::F3) {
            self.set_mode(ViewMode::PictureInPicture)?;
        }

        if window.input().is_key_pressed(Key::F4) {
            self.reset_main_camera();
        }

        if window.input().is_key_pressed(Key::F5) {
            self.secondary_height = 18.0;

            self.update_secondary_projection();
        }

        let mut zoom = 0.0;

        if window.input().is_key_down(Key::Up) {
            zoom -= 1.0;
        }

        if window.input().is_key_down(Key::Down) {
            zoom += 1.0;
        }

        if zoom != 0.0 {
            self.secondary_height =
                (self.secondary_height + zoom * delta_time * 10.0).clamp(4.0, 40.0);

            self.update_secondary_projection();
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.main_camera, window.input(), delta_time);
        }

        self.sync_cameras()?;

        let main = self.main_entity.ok_or(EngineError::InvalidEntity)?;

        let mut ctx = window.render_context();

        self.scene
            .render_views(&mut ctx, &mut self.renderer, &mut self.views, main)
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Multi Camera Rendering".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        MultiCameraWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
