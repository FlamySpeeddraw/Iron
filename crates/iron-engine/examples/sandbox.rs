use engine::{
    Camera, CameraController, CullMode, CursorMode, Engine, EngineError, EngineResult,
    FpsCameraController, FramebufferConfig, FramebufferId, Key, MeshId, RenderState,
    RenderbufferFormat, RenderbufferId, ShaderId, TextureConfig, TextureFormat, TextureId,
    TextureMagFilter, TextureMinFilter, TextureWrap, Transform, Vector3, VertexAttribute,
    VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/cube.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/cube.frag.glsl");

const TARGET_WIDTH: u32 = 320;
const TARGET_HEIGHT: u32 = 180;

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

struct FramebufferWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    framebuffer: Option<FramebufferId>,
    color_texture: Option<TextureId>,
    depth_buffer: Option<RenderbufferId>,
    camera: Camera,
    controller: FpsCameraController,
    transform: Transform,
    offscreen_enabled: bool,
    rotating: bool,
}

impl Default for FramebufferWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 1.5, 4.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        Self {
            shader: None,
            mesh: None,
            framebuffer: None,
            color_texture: None,
            depth_buffer: None,
            camera,
            controller,
            transform: Transform::IDENTITY,
            offscreen_enabled: true,
            rotating: true,
        }
    }
}

impl FramebufferWindow {
    fn reset_camera(&mut self) {
        self.camera.set_position(Vector3::new(0.0, 1.5, 4.0));

        self.camera.look_at(Vector3::ZERO, Vector3::UP);

        self.controller.sync_from_camera(&self.camera);
    }
}

impl WindowHandler for FramebufferWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        self.shader = Some(shader);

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

        let mesh = ctx.create_mesh(&vertices, &indices, &layout)?;

        self.mesh = Some(mesh);

        let pixels = vec![0_u8; TARGET_WIDTH as usize * TARGET_HEIGHT as usize * 4];

        let color_texture = ctx.create_texture_2d(
            TARGET_WIDTH,
            TARGET_HEIGHT,
            TextureFormat::Rgba8,
            &pixels,
            TextureConfig {
                min_filter: TextureMinFilter::Linear,
                mag_filter: TextureMagFilter::Linear,
                wrap_s: TextureWrap::ClampToEdge,
                wrap_t: TextureWrap::ClampToEdge,
                generate_mipmaps: false,
            },
        )?;

        self.color_texture = Some(color_texture);

        let depth_buffer =
            ctx.create_renderbuffer(TARGET_WIDTH, TARGET_HEIGHT, RenderbufferFormat::Depth24)?;

        self.depth_buffer = Some(depth_buffer);

        let framebuffer =
            ctx.create_framebuffer(FramebufferConfig::color_depth(color_texture, depth_buffer))?;

        self.framebuffer = Some(framebuffer);

        ctx.set_render_state(RenderState {
            cull_mode: CullMode::Back,
            depth_test: true,
            depth_write: true,
            ..RenderState::default()
        });

        let (width, height) = ctx.framebuffer_dimensions(framebuffer)?;

        println!("Framebuffer: {}x{}", width, height);

        println!("Maximum color attachments: {}", ctx.max_color_attachments(),);

        println!("Maximum draw buffers: {}", ctx.max_draw_buffers(),);

        println!("Maximum renderbuffer size: {}", ctx.max_renderbuffer_size(),);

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
            self.offscreen_enabled = !self.offscreen_enabled;

            println!("Offscreen rendering: {}", self.offscreen_enabled,);
        }

        if window.input().is_key_pressed(Key::F2) {
            self.reset_camera();
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.rotating {
            self.transform.rotate_x(delta_time * 0.4);
            self.transform.rotate_y(delta_time * 0.7);
        }

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let framebuffer = self
            .framebuffer
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let mut ctx = window.render_context();

        if self.offscreen_enabled {
            ctx.bind_framebuffer(framebuffer)?;
        } else {
            ctx.unbind_framebuffer()?;
        }

        ctx.set_clear_color(0.06, 0.06, 0.09, 1.0);
        ctx.clear();

        self.camera.set_aspect_ratio(ctx.aspect_ratio());

        ctx.set_uniform_mat4(shader, "uView", self.camera.view_matrix().to_array())?;

        ctx.set_uniform_mat4(
            shader,
            "uProjection",
            self.camera.projection_matrix().to_array(),
        )?;

        for z in -2..=2 {
            for x in -2..=2 {
                let mut transform = self.transform;

                transform.position = Vector3::new(x as f32 * 2.0, 0.0, z as f32 * 2.0);

                ctx.set_uniform_mat4(shader, "uModel", transform.to_matrix().to_array())?;

                ctx.draw_mesh(mesh, shader)?;
            }
        }

        if self.offscreen_enabled {
            ctx.unbind_framebuffer()?;

            ctx.blit_framebuffer_to_default(framebuffer)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Framebuffers".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        FramebufferWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
