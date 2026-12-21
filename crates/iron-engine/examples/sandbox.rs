mod common;

use std::{path::PathBuf, time::Instant};

use common::RenderBenchmark;

use engine::{
    Camera, Engine, EngineError, EngineResult, Key, ModelId, RenderSortMode, Scene,
    SceneThreadingConfig, ShaderId, ThreadPool, Transform, VSync, Vector3, Window, WindowConfig,
    WindowHandler,
};

const GRID_SIZE: usize = 100;
const GRID_SPACING: f32 = 3.0;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum ThreadingMode {
    #[default]
    Sequential,
    Transforms,
    RenderQueue,
    Full,
}

impl ThreadingMode {
    fn name(self) -> &'static str {
        match self {
            Self::Sequential => "Sequential",
            Self::Transforms => "Parallel Transforms",
            Self::RenderQueue => "Parallel Render Queue",
            Self::Full => "Full Multithreading",
        }
    }

    fn config(self) -> SceneThreadingConfig {
        SceneThreadingConfig {
            worker_count: ThreadPool::recommended_worker_count(),
            parallel_transforms: matches!(self, Self::Transforms | Self::Full),
            parallel_render_queue: matches!(self, Self::RenderQueue | Self::Full),
            minimum_transform_items: 1024,
            minimum_render_items: 1024,
        }
    }
}

struct Sandbox {
    scene: Scene,
    benchmark: RenderBenchmark,
    threading_mode: ThreadingMode,
    model: Option<ModelId>,
    shader: Option<ShaderId>,
}

impl Default for Sandbox {
    fn default() -> Self {
        Self {
            scene: Scene::with_name("Multithreading Benchmark"),
            benchmark: RenderBenchmark::new(),
            threading_mode: ThreadingMode::Sequential,
            model: None,
            shader: None,
        }
    }
}

impl Sandbox {
    fn set_threading_mode(&mut self, mode: ThreadingMode) -> EngineResult<()> {
        if self.threading_mode == mode {
            return Ok(());
        }

        match mode {
            ThreadingMode::Sequential => {
                self.scene.disable_multithreading();
            }

            _ => {
                self.scene
                    .enable_multithreading(mode.config())
                    .map_err(|error| {
                        eprintln!("[Multithreading] {error}");
                        EngineError::InvalidSceneTransform
                    })?;
            }
        }

        self.threading_mode = mode;

        self.benchmark.reset();

        self.print_configuration();

        Ok(())
    }

    fn print_configuration(&self) {
        println!();
        println!("========== THREADING CONFIGURATION ==========");
        println!("Mode                : {}", self.threading_mode.name(),);
        println!("Workers             : {}", self.scene.worker_count(),);
        println!(
            "Parallel Transforms : {}",
            self.scene
                .threading_config()
                .is_some_and(|config| config.parallel_transforms),
        );
        println!(
            "Parallel Queue      : {}",
            self.scene
                .threading_config()
                .is_some_and(|config| config.parallel_render_queue),
        );
        println!(
            "Frustum Culling     : {}",
            self.scene.frustum_culling_enabled(),
        );
        println!(
            "Automatic Instancing: {}",
            self.scene.automatic_instancing_enabled(),
        );
        println!("Sort Mode           : {:?}", self.scene.render_sort_mode(),);
        println!("=============================================");
    }

    fn create_camera(&mut self) -> EngineResult<()> {
        let mut camera = Camera::perspective(60.0_f32.to_radians(), 16.0 / 9.0, 0.1, 1000.0)
            .ok_or(EngineError::InvalidSceneCameraTransform)?;

        if !camera.set_position(Vector3::new(0.0, 100.0, 180.0)) {
            return Err(EngineError::InvalidSceneCameraTransform);
        }

        if !camera.look_at(Vector3::ZERO, Vector3::new(0.0, 1.0, 0.0)) {
            return Err(EngineError::InvalidSceneCameraTransform);
        }

        let entity = self.scene.create_entity("Camera");

        self.scene.set_camera(entity, camera)?;
        self.scene.set_active_camera(entity)?;

        Ok(())
    }

    fn create_grid(&mut self, model: ModelId) -> EngineResult<()> {
        let offset = (GRID_SIZE - 1) as f32 * GRID_SPACING * 0.5;

        for z in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                let position = Vector3::new(
                    x as f32 * GRID_SPACING - offset,
                    0.0,
                    z as f32 * GRID_SPACING - offset,
                );

                let entity = self.scene.create_entity(format!("Cube_{x}_{z}"));

                self.scene
                    .set_transform(entity, Transform::from_position(position))?;

                self.scene.set_model(entity, model)?;
            }
        }

        Ok(())
    }

    fn process_input(&mut self, window: &mut Window) -> EngineResult<()> {
        let input = window.input();

        if input.is_key_pressed(Key::F1) {
            self.set_threading_mode(ThreadingMode::Sequential)?;
        }

        if input.is_key_pressed(Key::F2) {
            self.set_threading_mode(ThreadingMode::Transforms)?;
        }

        if input.is_key_pressed(Key::F3) {
            self.set_threading_mode(ThreadingMode::RenderQueue)?;
        }

        if input.is_key_pressed(Key::F4) {
            self.set_threading_mode(ThreadingMode::Full)?;
        }

        if input.is_key_pressed(Key::F5) {
            self.scene.toggle_frustum_culling();

            self.benchmark.reset();
            self.print_configuration();
        }

        if input.is_key_pressed(Key::F6) {
            self.scene.toggle_automatic_instancing();

            self.benchmark.reset();
            self.print_configuration();
        }

        if input.is_key_pressed(Key::F7) {
            let mode = RenderBenchmark::next_sort_mode(self.scene.render_sort_mode());

            self.scene.set_render_sort_mode(mode);

            self.benchmark.reset();
            self.print_configuration();
        }

        if input.is_key_pressed(Key::F8) {
            self.benchmark.reset();

            println!("[Benchmark] Reset");
        }

        if input.is_key_pressed(Key::Escape) {
            window.close();
        }

        Ok(())
    }
}

impl WindowHandler for Sandbox {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");

        let mut ctx = window.render_context();

        let shader = ctx.create_shader_from_files(
            assets.join("shaders/pbr.vert.glsl"),
            assets.join("shaders/pbr.frag.glsl"),
        )?;

        self.shader = Some(shader);

        let model = ctx.load_pbr_model(assets.join("models/shadow/cube.obj"), shader)?;

        self.model = Some(model);

        self.create_camera()?;
        self.create_grid(model)?;

        self.scene
            .set_ambient_light(Vector3::new(1.0, 1.0, 1.0), 0.5);

        self.scene.set_frustum_culling_enabled(true);

        self.scene.set_automatic_instancing_enabled(true);

        self.scene.set_minimum_instance_count(2);

        self.scene.register_instancing_shader(shader);

        self.scene
            .set_render_sort_mode(RenderSortMode::StateOptimized);

        self.scene.set_shadows_enabled(false);
        self.scene.set_ibl_enabled(false);

        println!();
        println!("========== IRON ENGINE MULTITHREADING ==========");
        println!("Objects           : {}", GRID_SIZE * GRID_SIZE);
        println!("Entities          : {}", self.scene.entity_count());
        println!(
            "Available Workers : {}",
            ThreadPool::recommended_worker_count(),
        );
        println!("-------------------------------------------------");
        println!("F1     : Sequential");
        println!("F2     : Parallel Transforms");
        println!("F3     : Parallel Render Queue");
        println!("F4     : Full Multithreading");
        println!("F5     : Toggle Frustum Culling");
        println!("F6     : Toggle Automatic Instancing");
        println!("F7     : Change Sort Mode");
        println!("F8     : Reset Benchmark");
        println!("Escape : Exit");
        println!("=================================================");

        self.print_configuration();

        self.benchmark.reset();

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        self.process_input(window)?;

        let mut ctx = window.render_context();

        let start = Instant::now();

        self.scene.render(&mut ctx)?;

        let elapsed = start.elapsed();

        self.benchmark.record(&self.scene, elapsed);

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        self.scene.disable_multithreading();

        let mut ctx = window.render_context();

        if let Err(error) = self.scene.destroy_render_queue(&mut ctx) {
            eprintln!("[Render Queue Cleanup] {error}");
        }

        self.scene.clear();

        if let Some(model) = self.model.take()
            && let Err(error) = ctx.delete_model(model)
        {
            eprintln!("[Model Cleanup] {error}");
        }

        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("[Shader Cleanup] {error}");
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Multithreading Benchmark".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            vsync: VSync::Disabled,
            ..Default::default()
        },
        Sandbox::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
