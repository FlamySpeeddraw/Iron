use engine::{
    Camera, CameraController, CullMode, CursorMode, Engine, EngineResult, FpsCameraController,
    InstanceBufferId, InstanceData, Key, MeshId, RenderState, ShaderId, Transform, Vector3,
    VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const GRID_SIZE: usize = 100;
const INSTANCE_COUNT: usize = GRID_SIZE * GRID_SIZE;

const INSTANCED_VERTEX_SHADER: &str = include_str!("../assets/shaders/instanced.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/instanced.frag.glsl");

const CLASSIC_VERTEX_SHADER: &str = r#"
#version 330 core

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aColor;

layout(std140) uniform CameraData
{
    mat4 uView;
    mat4 uProjection;
    mat4 uViewProjection;
    vec4 uCameraPosition;
};

uniform mat4 uModel;
uniform vec4 uColor;

out vec4 vColor;

void main()
{
    vColor = vec4(aColor, 1.0) * uColor;

    gl_Position =
        uViewProjection *
        uModel *
        vec4(aPosition, 1.0);
}
"#;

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
    instanced_shader: ShaderId,
    classic_shader: ShaderId,
    instance_buffer: InstanceBufferId,
}

struct InstancingWindow {
    resources: Option<Resources>,
    instances: Vec<InstanceData>,
    camera: Camera,
    controller: FpsCameraController,
    instanced: bool,
    animated: bool,
    elapsed: f32,
    fps_elapsed: f32,
    fps_frames: u32,
}

impl Default for InstancingWindow {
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
            instances: Vec::with_capacity(INSTANCE_COUNT),
            camera,
            controller,
            instanced: true,
            animated: false,
            elapsed: 0.0,
            fps_elapsed: 0.0,
            fps_frames: 0,
        }
    }
}

impl InstancingWindow {
    fn rebuild_instances(&mut self) {
        self.instances.clear();

        let center = (GRID_SIZE - 1) as f32 * 0.5;

        for z in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                let px = (x as f32 - center) * 1.5;
                let pz = (z as f32 - center) * 1.5;

                let phase = x as f32 * 0.15 + z as f32 * 0.15 + self.elapsed;

                let height = phase.sin() * 2.0;

                let mut transform = Transform::from_position(Vector3::new(px, height, pz));

                transform.rotate_y(self.elapsed + phase * 0.25);

                let color = [
                    x as f32 / GRID_SIZE as f32,
                    0.4 + phase.sin() * 0.3,
                    z as f32 / GRID_SIZE as f32,
                    1.0,
                ];

                self.instances
                    .push(InstanceData::from_transform(transform, color));
            }
        }
    }

    fn update_statistics(&mut self, delta_time: f32) {
        self.fps_elapsed += delta_time;
        self.fps_frames += 1;

        if self.fps_elapsed >= 1.0 {
            let fps = self.fps_frames as f32 / self.fps_elapsed;

            let draw_calls = if self.instanced {
                1
            } else {
                self.instances.len()
            };

            println!(
                "FPS: {:.1} | Instances: {} | Draw calls: {} | Mode: {}",
                fps,
                self.instances.len(),
                draw_calls,
                if self.instanced {
                    "Instanced"
                } else {
                    "Classic"
                },
            );

            self.fps_elapsed = 0.0;
            self.fps_frames = 0;
        }
    }
}

impl WindowHandler for InstancingWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        self.rebuild_instances();

        let mut ctx = window.render_context();

        let instanced_shader = ctx.create_shader(INSTANCED_VERTEX_SHADER, FRAGMENT_SHADER)?;

        let classic_shader = ctx.create_shader(CLASSIC_VERTEX_SHADER, FRAGMENT_SHADER)?;

        ctx.bind_camera_uniform_block(instanced_shader)?;
        ctx.bind_camera_uniform_block(classic_shader)?;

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

        let instance_buffer = ctx.create_instance_buffer(INSTANCE_COUNT)?;

        ctx.update_instance_buffer(instance_buffer, &self.instances)?;

        ctx.set_render_state(RenderState {
            cull_mode: CullMode::Back,
            depth_test: true,
            depth_write: true,
            ..RenderState::default()
        });

        self.resources = Some(Resources {
            mesh,
            instanced_shader,
            classic_shader,
            instance_buffer,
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
            self.instanced = !self.instanced;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.animated = !self.animated;
        }

        if window.input().is_key_pressed(Key::F3) {
            self.camera.set_position(Vector3::new(0.0, 65.0, 110.0));

            self.camera.look_at(Vector3::ZERO, Vector3::UP);

            self.controller.sync_from_camera(&self.camera);
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.animated {
            self.elapsed += delta_time;

            self.rebuild_instances();
        }

        let Some(resources) = &self.resources else {
            return Ok(());
        };

        let mut ctx = window.render_context();

        self.camera.set_aspect_ratio(ctx.viewport_aspect_ratio());

        ctx.update_camera_uniform_buffer(&self.camera)?;

        if self.instanced {
            if self.animated {
                ctx.update_instance_buffer(resources.instance_buffer, &self.instances)?;
            }

            ctx.draw_mesh_instanced(
                resources.mesh,
                resources.instanced_shader,
                resources.instance_buffer,
            )?;
        } else {
            for instance in &self.instances {
                ctx.set_uniform_mat4(
                    resources.classic_shader,
                    "uModel",
                    instance.model.to_array(),
                )?;

                ctx.set_uniform_vec4(resources.classic_shader, "uColor", instance.color)?;

                ctx.draw_mesh(resources.mesh, resources.classic_shader)?;
            }

            if self.animated {
                ctx.update_instance_buffer(resources.instance_buffer, &self.instances)?;
            }
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Instanced Rendering".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        InstancingWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
