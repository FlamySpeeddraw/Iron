use engine::{
    Camera, CameraController, CullMode, CursorMode, Engine, EngineError, EngineResult,
    FpsCameraController, Key, MaterialId, MeshId, RenderState, SamplerConfig, ShaderId,
    TextureConfig, TextureFormat, Transform, Vector3, VertexAttribute, VertexLayout, Window,
    WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/material.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/material.frag.glsl");

const COLORS: [[f32; 4]; 9] = [
    [1.0, 0.25, 0.25, 1.0],
    [0.25, 1.0, 0.25, 1.0],
    [0.25, 0.45, 1.0, 1.0],
    [1.0, 0.85, 0.2, 1.0],
    [0.65, 0.25, 1.0, 1.0],
    [0.2, 1.0, 1.0, 1.0],
    [1.0, 0.45, 0.15, 1.0],
    [1.0, 1.0, 1.0, 1.0],
    [1.0, 0.25, 0.65, 1.0],
];

fn checkerboard(width: u32, height: u32, cell_size: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);

    for y in 0..height {
        for x in 0..width {
            let value = if (x / cell_size + y / cell_size) % 2 == 0 {
                230
            } else {
                65
            };

            pixels.extend_from_slice(&[value, value, value, 255]);
        }
    }

    pixels
}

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
        [4, 5, 6, 7],
        [1, 0, 3, 2],
        [0, 4, 7, 3],
        [5, 1, 2, 6],
        [7, 6, 2, 3],
        [0, 1, 5, 4],
    ];

    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    let mut vertices = Vec::with_capacity(120);
    let mut indices = Vec::with_capacity(36);

    for (face_index, face) in faces.iter().enumerate() {
        for (corner, uv) in face.iter().zip(uvs.iter()) {
            vertices.extend_from_slice(&positions[*corner]);

            vertices.extend_from_slice(uv);
        }

        let base = face_index as u32 * 4;

        indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
    }

    (vertices, indices)
}

struct MaterialObject {
    material: MaterialId,
    transform: Transform,
}

struct TexturedMaterialWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    objects: Vec<MaterialObject>,
    camera: Camera,
    controller: FpsCameraController,
    rotating: bool,
}

impl Default for TexturedMaterialWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 5.0, 8.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        Self {
            shader: None,
            mesh: None,
            objects: Vec::new(),
            camera,
            controller,
            rotating: true,
        }
    }
}

impl WindowHandler for TexturedMaterialWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        let (vertices, indices) = cube_geometry();

        let layout = VertexLayout::new(
            20,
            vec![
                VertexAttribute {
                    location: 0,
                    components: 3,
                    offset: 0,
                },
                VertexAttribute {
                    location: 1,
                    components: 2,
                    offset: 12,
                },
            ],
        );

        let mesh = ctx.create_mesh(&vertices, &indices, &layout)?;

        let pixels = checkerboard(256, 256, 32);

        let texture = ctx.create_texture_2d(
            256,
            256,
            TextureFormat::Rgba8,
            &pixels,
            TextureConfig::default(),
        )?;

        let sampler = ctx.create_sampler(SamplerConfig::linear_mipmap())?;

        let state = RenderState {
            cull_mode: CullMode::Back,
            depth_test: true,
            depth_write: true,
            ..RenderState::default()
        };

        for (index, color) in COLORS.iter().enumerate() {
            let material = ctx.create_material(shader)?;

            ctx.set_material_render_state(material, state)?;

            ctx.set_material_texture(material, "uAlbedo", texture, Some(sampler), 0)?;

            ctx.set_material_vec4(material, "uTint", *color)?;

            let tiling = (index % 3 + 1) as f32;

            ctx.set_material_vec2(material, "uTiling", [tiling, tiling])?;

            let x = (index % 3) as f32 - 1.0;
            let z = (index / 3) as f32 - 1.0;

            let transform = Transform::from_position(Vector3::new(x * 2.0, 0.0, z * 2.0));

            self.objects.push(MaterialObject {
                material,
                transform,
            });
        }

        self.shader = Some(shader);
        self.mesh = Some(mesh);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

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

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if window.input().is_key_pressed(Key::F1) {
            self.camera.set_position(Vector3::new(0.0, 5.0, 8.0));

            self.camera.look_at(Vector3::ZERO, Vector3::UP);

            self.controller.sync_from_camera(&self.camera);
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.rotating {
            for object in &mut self.objects {
                object.transform.rotate_y(delta_time * 0.5);

                object.transform.rotate_x(delta_time * 0.2);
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

        for object in &self.objects {
            ctx.set_uniform_mat4(shader, "uModel", object.transform.to_matrix().to_array())?;

            ctx.draw_mesh_with_material(mesh, object.material)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Textured Materials".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        TexturedMaterialWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
