use engine::{
    Camera, CameraClearMode, CameraController, CameraView, CursorMode, Engine, EngineResult,
    FpsCameraController, Key, MeshId, MultiCameraRenderer, Projection, ShaderId, Transform,
    Vector3, VertexAttribute, VertexLayout, ViewportLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/camera_ubo.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/camera_ubo.frag.glsl");

const SECOND_FRAGMENT_SHADER: &str = r#"
#version 330 core

in vec3 vColor;

out vec4 FragColor;

void main()
{
    FragColor = vec4(1.0 - vColor, 1.0);
}
"#;

const VERTICES: &[f32] = &[
    -0.5, -0.5, -0.5, 1.0, 0.0, 0.0, 0.5, -0.5, -0.5, 0.0, 1.0, 0.0, 0.5, 0.5, -0.5, 0.0, 0.0, 1.0,
    -0.5, 0.5, -0.5, 1.0, 1.0, 0.0, -0.5, -0.5, 0.5, 1.0, 0.0, 1.0, 0.5, -0.5, 0.5, 0.0, 1.0, 1.0,
    0.5, 0.5, 0.5, 1.0, 1.0, 1.0, -0.5, 0.5, 0.5, 0.2, 0.4, 0.8,
];

const INDICES: &[u32] = &[
    0, 3, 2, 0, 2, 1, 4, 5, 6, 4, 6, 7, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5, 0, 1, 5, 0, 5, 4, 3, 7,
    6, 3, 6, 2,
];

struct Resources {
    mesh: MeshId,
    first_shader: ShaderId,
    second_shader: ShaderId,
}

struct CameraBufferWindow {
    resources: Option<Resources>,
    views: Vec<CameraView>,
    renderer: MultiCameraRenderer,
    controller: FpsCameraController,
    rotation: f32,
    rotating: bool,
}

impl Default for CameraBufferWindow {
    fn default() -> Self {
        let mut main = Camera::default();

        main.set_position(Vector3::new(0.0, 3.0, 12.0));
        main.look_at(Vector3::ZERO, Vector3::UP);

        let mut secondary = Camera::default();

        secondary.set_projection(Projection::Orthographic {
            height: 14.0,
            near: 0.1,
            far: 100.0,
        });

        secondary.set_position(Vector3::new(0.0, 20.0, 0.0));

        secondary.look_at(Vector3::ZERO, Vector3::FORWARD);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&main);

        Self {
            resources: None,
            views: vec![
                CameraView::new(main, ViewportLayout::fullscreen())
                    .with_clear_mode(CameraClearMode::ColorDepth([0.05, 0.07, 0.10, 1.0])),
                CameraView::new(secondary, ViewportLayout::bottom_right(0.3, 0.3, 16))
                    .with_order(1)
                    .with_clear_mode(CameraClearMode::ColorDepth([0.12, 0.14, 0.18, 1.0])),
            ],
            renderer: MultiCameraRenderer::new(),
            controller,
            rotation: 0.0,
            rotating: true,
        }
    }
}

impl WindowHandler for CameraBufferWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let first_shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        let second_shader = ctx.create_shader(VERTEX_SHADER, SECOND_FRAGMENT_SHADER)?;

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

        ctx.bind_camera_uniform_block(first_shader)?;
        ctx.bind_camera_uniform_block(second_shader)?;

        self.resources = Some(Resources {
            mesh,
            first_shader,
            second_shader,
        });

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
            let enabled = self.views[1].is_enabled();

            self.views[1].set_enabled(!enabled);
        }

        if window.input().is_key_pressed(Key::F2) {
            self.views[0].set_layout(ViewportLayout::fullscreen());

            self.views[1].set_layout(ViewportLayout::bottom_right(0.3, 0.3, 16));

            self.views[1].set_enabled(true);
        }

        if window.input().is_key_pressed(Key::F3) {
            self.views[0].set_layout(ViewportLayout::left_half());

            self.views[1].set_layout(ViewportLayout::right_half());

            self.views[1].set_enabled(true);
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if self.rotating {
            self.rotation = (self.rotation + delta_time).rem_euclid(std::f32::consts::TAU);
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(self.views[0].camera_mut(), window.input(), delta_time);
        }

        let Some(resources) = &self.resources else {
            return Ok(());
        };

        let rotation = self.rotation;

        let mut ctx = window.render_context();

        self.renderer
            .render_cameras(&mut ctx, &mut self.views, |ctx, camera| {
                ctx.update_camera_uniform_buffer(camera)?;

                for z in -2..=2 {
                    for x in -2..=2 {
                        let shader = if (x + z) % 2 == 0 {
                            resources.first_shader
                        } else {
                            resources.second_shader
                        };

                        let mut transform = Transform::from_position(Vector3::new(
                            x as f32 * 2.0,
                            0.0,
                            z as f32 * 2.0,
                        ));

                        transform.rotate_y(rotation);

                        ctx.set_uniform_mat4(shader, "uModel", transform.to_matrix().to_array())?;

                        ctx.draw_mesh(resources.mesh, shader)?;
                    }
                }

                Ok(())
            })
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Camera Uniform Buffer".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        CameraBufferWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
