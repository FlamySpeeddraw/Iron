use engine::{
    Camera, CullMode, Engine, EngineError, EngineResult, Key, MeshId, RenderContext, RenderState,
    ShaderId, Transform, Vector3, VertexAttribute, VertexLayout, Viewport, Window, WindowConfig,
    WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/cube.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/cube.frag.glsl");

const BACKGROUNDS: [[f32; 4]; 4] = [
    [0.06, 0.10, 0.18, 1.0],
    [0.18, 0.06, 0.08, 1.0],
    [0.06, 0.18, 0.10, 1.0],
    [0.12, 0.06, 0.18, 1.0],
];

const CAMERA_POSITIONS: [Vector3; 4] = [
    Vector3::new(5.0, 4.0, 8.0),
    Vector3::new(-8.0, 3.0, 5.0),
    Vector3::new(0.0, 10.0, 0.0),
    Vector3::new(0.0, 2.0, -10.0),
];

fn cube_geometry() -> (Vec<f32>, Vec<u32>) {
    let positions = [
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, 0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
    ];

    let faces = [
        ([4, 5, 6, 7], [1.0, 0.2, 0.2]),
        ([1, 0, 3, 2], [0.2, 1.0, 0.2]),
        ([0, 4, 7, 3], [0.2, 0.2, 1.0]),
        ([5, 1, 2, 6], [1.0, 1.0, 0.2]),
        ([7, 6, 2, 3], [0.2, 1.0, 1.0]),
        ([0, 1, 5, 4], [1.0, 0.2, 1.0]),
    ];

    let mut vertices = Vec::with_capacity(144);
    let mut indices = Vec::with_capacity(36);

    for (face, color) in faces {
        let base = (vertices.len() / 6) as u32;

        for index in face {
            vertices.extend_from_slice(&positions[index]);
            vertices.extend_from_slice(&color);
        }

        indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
    }

    (vertices, indices)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    #[default]
    Fullscreen,
    SplitScreen,
    QuadView,
    PictureInPicture,
}

impl ViewMode {
    fn viewports(self, width: i32, height: i32) -> Vec<Viewport> {
        let half_width = width / 2;
        let half_height = height / 2;

        let viewports = match self {
            Self::Fullscreen => {
                vec![Viewport::full(width, height)]
            }

            Self::SplitScreen => {
                vec![
                    Viewport::new(0, 0, half_width, height),
                    Viewport::new(half_width, 0, width - half_width, height),
                ]
            }

            Self::QuadView => {
                vec![
                    Viewport::new(0, half_height, half_width, height - half_height),
                    Viewport::new(
                        half_width,
                        half_height,
                        width - half_width,
                        height - half_height,
                    ),
                    Viewport::new(0, 0, half_width, half_height),
                    Viewport::new(half_width, 0, width - half_width, half_height),
                ]
            }

            Self::PictureInPicture => {
                let margin = 12;

                let inset_width = width / 3;
                let inset_height = height / 3;

                vec![
                    Viewport::full(width, height),
                    Viewport::new(
                        width - inset_width - margin,
                        margin,
                        inset_width,
                        inset_height,
                    ),
                ]
            }
        };

        viewports
            .into_iter()
            .filter(|viewport| viewport.fits_within(width, height))
            .collect()
    }
}

struct ViewportWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    camera: Camera,
    transform: Transform,
    mode: ViewMode,
    rotating: bool,
    use_scissor: bool,
}

impl Default for ViewportWindow {
    fn default() -> Self {
        Self {
            shader: None,
            mesh: None,
            camera: Camera::default(),
            transform: Transform::IDENTITY,
            mode: ViewMode::Fullscreen,
            rotating: true,
            use_scissor: true,
        }
    }
}

impl ViewportWindow {
    fn render_scene(
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        mesh: MeshId,
        camera: &Camera,
        transform: Transform,
    ) -> EngineResult<()> {
        ctx.set_uniform_mat4(shader, "uView", camera.view_matrix().to_array())?;

        ctx.set_uniform_mat4(shader, "uProjection", camera.projection_matrix().to_array())?;

        for z in -1..=1 {
            for x in -1..=1 {
                let mut object = transform;

                object.position = Vector3::new(x as f32 * 2.0, 0.0, z as f32 * 2.0);

                ctx.set_uniform_mat4(shader, "uModel", object.to_matrix().to_array())?;

                ctx.draw_mesh(mesh, shader)?;
            }
        }

        Ok(())
    }

    fn set_mode(&mut self, mode: ViewMode) {
        if self.mode != mode {
            self.mode = mode;

            println!("View mode: {:?}", self.mode);
        }
    }
}

impl WindowHandler for ViewportWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        self.shader = Some(ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?);

        let (vertices, indices) = cube_geometry();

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

        self.mesh = Some(ctx.create_mesh(&vertices, &indices, &layout)?);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        if window.input().is_key_pressed(Key::Escape) {
            window.close();

            return Ok(());
        }

        if window.input().is_key_pressed(Key::F1) {
            self.set_mode(ViewMode::Fullscreen);
        }

        if window.input().is_key_pressed(Key::F2) {
            self.set_mode(ViewMode::SplitScreen);
        }

        if window.input().is_key_pressed(Key::F3) {
            self.set_mode(ViewMode::QuadView);
        }

        if window.input().is_key_pressed(Key::F4) {
            self.set_mode(ViewMode::PictureInPicture);
        }

        if window.input().is_key_pressed(Key::F5) {
            self.use_scissor = !self.use_scissor;

            println!("Scissor Test: {}", self.use_scissor,);
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if self.rotating {
            let delta_time = delta_time.min(0.1);

            self.transform.rotate_x(delta_time * 0.4);
            self.transform.rotate_y(delta_time * 0.7);
        }

        let (width, height) = window.framebuffer_size();

        if width <= 0 || height <= 0 {
            return Ok(());
        }

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let viewports = self.mode.viewports(width, height);

        let mut ctx = window.render_context();

        ctx.reset_viewport()?;
        ctx.disable_scissor()?;

        ctx.set_render_state(RenderState {
            cull_mode: CullMode::Back,
            depth_test: true,
            depth_write: true,
            ..RenderState::default()
        });

        ctx.set_clear_color(0.02, 0.02, 0.02, 1.0);
        ctx.clear();

        for (index, viewport) in viewports.into_iter().enumerate() {
            let position = CAMERA_POSITIONS[index];

            let up = if index == 2 {
                Vector3::FORWARD
            } else {
                Vector3::UP
            };

            self.camera.set_position(position);

            self.camera.look_at(Vector3::ZERO, up);

            self.camera.set_aspect_ratio(viewport.aspect_ratio());

            let color = BACKGROUNDS[index];

            let render = |ctx: &mut RenderContext<'_>| {
                ctx.set_clear_color(color[0], color[1], color[2], color[3]);

                ctx.clear();

                Self::render_scene(ctx, shader, mesh, &self.camera, self.transform)
            };

            if self.use_scissor {
                ctx.with_viewport(viewport, render)?;
            } else {
                ctx.apply_viewport(viewport)?;

                render(&mut ctx)?;
            }
        }

        ctx.disable_scissor()?;
        ctx.reset_viewport()?;

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Viewport & Scissor Test".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        ViewportWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
