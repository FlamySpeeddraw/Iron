use engine::{
    BufferUsage, Camera, CameraController, ComputeShaderId, CullMode, CursorMode, Engine,
    EngineError, EngineResult, FpsCameraController, Key, MeshId, RenderState, ShaderId,
    ShaderStorageBufferId, Vector3, VertexAttribute, VertexLayout, Window, WindowConfig,
    WindowHandler, WorkgroupCount,
};

const GRID_SIZE: u32 = 100;
const INSTANCE_COUNT: u32 = GRID_SIZE * GRID_SIZE;
const LOCAL_SIZE: u32 = 256;
const INSTANCE_SIZE: usize = 32;

const COMPUTE_SHADER: &str = include_str!("../assets/shaders/compute_wave.comp.glsl");

const VERTEX_SHADER: &str = include_str!("../assets/shaders/compute_wave.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/compute_wave.frag.glsl");

const VERTICES: &[f32] = &[
    -0.5, -0.5, -0.5, 0.6, 0.6, 0.6, 0.5, -0.5, -0.5, 0.6, 0.6, 0.6, 0.5, 0.5, -0.5, 1.0, 1.0, 1.0,
    -0.5, 0.5, -0.5, 1.0, 1.0, 1.0, -0.5, -0.5, 0.5, 0.6, 0.6, 0.6, 0.5, -0.5, 0.5, 0.6, 0.6, 0.6,
    0.5, 0.5, 0.5, 1.0, 1.0, 1.0, -0.5, 0.5, 0.5, 1.0, 1.0, 1.0,
];

const INDICES: &[u32] = &[
    0, 3, 2, 0, 2, 1, 4, 5, 6, 4, 6, 7, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5, 0, 1, 5, 0, 5, 4, 3, 7,
    6, 3, 6, 2,
];

struct Resources {
    mesh: MeshId,
    shader: ShaderId,
    compute: ComputeShaderId,
    buffer: ShaderStorageBufferId,
}

struct ComputeWindow {
    resources: Option<Resources>,
    camera: Camera,
    controller: FpsCameraController,
    elapsed: f32,
    speed: f32,
    animated: bool,
    dirty: bool,
    fps_elapsed: f32,
    fps_frames: u32,
}

impl Default for ComputeWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 65.0, 110.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        let mut config = controller.config();

        config.movement_speed = 25.0;

        controller.set_config(config);
        controller.sync_from_camera(&camera);

        Self {
            resources: None,
            camera,
            controller,
            elapsed: 0.0,
            speed: 1.0,
            animated: true,
            dirty: true,
            fps_elapsed: 0.0,
            fps_frames: 0,
        }
    }
}

impl ComputeWindow {
    fn update_statistics(&mut self, delta_time: f32) {
        self.fps_elapsed += delta_time;
        self.fps_frames += 1;

        if self.fps_elapsed >= 1.0 {
            let fps = self.fps_frames as f32 / self.fps_elapsed;

            println!(
                "FPS: {:.1} | Instances: {} | Draw calls: 1 | Speed: {:.2}",
                fps, INSTANCE_COUNT, self.speed,
            );

            self.fps_elapsed = 0.0;
            self.fps_frames = 0;
        }
    }
}

impl WindowHandler for ComputeWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let limits = ctx.compute_limits();

        println!("{limits:#?}");

        if !limits.supports_local_size([LOCAL_SIZE, 1, 1]) {
            return Err(EngineError::InvalidWorkgroupCount);
        }

        let compute = ctx.create_compute_shader(COMPUTE_SHADER)?;

        let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        ctx.bind_camera_uniform_block(shader)?;

        let buffer = ctx.create_shader_storage_buffer(
            INSTANCE_COUNT as usize * INSTANCE_SIZE,
            BufferUsage::Dynamic,
        )?;

        ctx.bind_shader_storage_buffer(buffer, 0)?;

        ctx.set_compute_uniform_uint(compute, "uGridSize", GRID_SIZE)?;

        ctx.set_compute_uniform_uint(compute, "uInstanceCount", INSTANCE_COUNT)?;

        let layout = VertexLayout {
            stride: 24,
            attributes: vec![
                VertexAttribute {
                    location: 0,
                    components: 3,
                    offset: 0,
                },
                VertexAttribute {
                    location: 1,
                    components: 3,
                    offset: 12,
                },
            ],
        };

        let mesh = ctx.create_mesh(VERTICES, INDICES, &layout)?;

        ctx.set_render_state(RenderState {
            cull_mode: CullMode::Back,
            depth_test: true,
            depth_write: true,
            ..RenderState::default()
        });

        self.resources = Some(Resources {
            mesh,
            shader,
            compute,
            buffer,
        });

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.update_statistics(delta_time);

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
            self.animated = !self.animated;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.speed = (self.speed * 0.5).max(0.125);
        }

        if window.input().is_key_pressed(Key::F3) {
            self.speed = (self.speed * 2.0).min(16.0);
        }

        if window.input().is_key_pressed(Key::F4) {
            self.elapsed = 0.0;
            self.speed = 1.0;
            self.dirty = true;
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.animated {
            self.elapsed =
                (self.elapsed + delta_time * self.speed).rem_euclid(std::f32::consts::TAU);

            self.dirty = true;
        }

        let Some(resources) = &self.resources else {
            return Ok(());
        };

        let mut ctx = window.render_context();

        self.camera.set_aspect_ratio(ctx.viewport_aspect_ratio());

        ctx.update_camera_uniform_buffer(&self.camera)?;

        ctx.bind_shader_storage_buffer(resources.buffer, 0)?;

        if self.dirty {
            let groups = WorkgroupCount::from_elements(INSTANCE_COUNT, LOCAL_SIZE)
                .ok_or(EngineError::InvalidWorkgroupCount)?;

            ctx.set_compute_uniform_float(resources.compute, "uTime", self.elapsed)?;

            ctx.dispatch_compute_groups(resources.compute, groups)?;

            ctx.compute_memory_barrier()?;

            self.dirty = false;
        }

        ctx.draw_mesh_instances(resources.mesh, resources.shader, INSTANCE_COUNT)?;

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Compute Shaders".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        ComputeWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
