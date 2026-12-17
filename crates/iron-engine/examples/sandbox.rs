use engine::{
    Camera, CameraController, CullMode, CursorMode, DirectionalLight, Engine, EngineError,
    EngineResult, FpsCameraController, Key, LightAttenuation, MaterialId, MeshId, PointLight,
    RenderState, SamplerConfig, ShaderId, SpotLight, TextureConfig, TextureFormat, Transform,
    Vector3, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = include_str!("../assets/shaders/lighting.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../assets/shaders/lighting.frag.glsl");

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
                100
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
        ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
        ([1, 0, 3, 2], [0.0, 0.0, -1.0]),
        ([0, 4, 7, 3], [-1.0, 0.0, 0.0]),
        ([5, 1, 2, 6], [1.0, 0.0, 0.0]),
        ([7, 6, 2, 3], [0.0, 1.0, 0.0]),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
    ];

    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    let mut vertices = Vec::with_capacity(192);
    let mut indices = Vec::with_capacity(36);

    for (face_index, (face, normal)) in faces.iter().enumerate() {
        for (corner, uv) in face.iter().zip(uvs.iter()) {
            vertices.extend_from_slice(&positions[*corner]);

            vertices.extend_from_slice(normal);
            vertices.extend_from_slice(uv);
        }

        let base = face_index as u32 * 4;

        indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
    }

    (vertices, indices)
}

struct SceneObject {
    material: MaterialId,
    transform: Transform,
    rotating: bool,
}

struct LightingWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    objects: Vec<SceneObject>,
    camera: Camera,
    controller: FpsCameraController,
    directional_light: DirectionalLight,
    point_light: PointLight,
    spot_light: SpotLight,
    directional_enabled: bool,
    point_enabled: bool,
    spot_enabled: bool,
    rotating: bool,
    elapsed_time: f32,
}

impl Default for LightingWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(0.0, 5.0, 9.0));

        camera.look_at(Vector3::ZERO, Vector3::UP);

        let mut controller = FpsCameraController::default();

        controller.sync_from_camera(&camera);

        Self {
            shader: None,
            mesh: None,
            objects: Vec::new(),
            camera,
            controller,
            directional_light: DirectionalLight {
                direction: Vector3::new(-0.5, -1.0, -0.3),
                color: Vector3::new(1.0, 0.95, 0.85),
                intensity: 0.6,
            },
            point_light: PointLight {
                position: Vector3::new(3.0, 2.5, 0.0),
                color: Vector3::new(1.0, 0.6, 0.25),
                intensity: 2.0,
                attenuation: LightAttenuation::default(),
            },
            spot_light: SpotLight {
                intensity: 2.0,
                inner_angle: 12.5_f32.to_radians(),
                outer_angle: 20.0_f32.to_radians(),
                ..SpotLight::default()
            },
            directional_enabled: true,
            point_enabled: true,
            spot_enabled: false,
            rotating: true,
            elapsed_time: 0.0,
        }
    }
}

impl WindowHandler for LightingWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        let (vertices, indices) = cube_geometry();

        let layout = VertexLayout::new(
            32,
            vec![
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
                VertexAttribute {
                    location: 2,
                    components: 2,
                    offset: 24,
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

        let base_material = ctx.create_material(shader)?;

        ctx.set_material_render_state(base_material, state)?;

        ctx.set_material_texture(base_material, "uAlbedo", texture, Some(sampler), 0)?;

        ctx.set_material_vec4(base_material, "uTint", [1.0, 1.0, 1.0, 1.0])?;

        ctx.set_material_vec2(base_material, "uTiling", [1.0, 1.0])?;

        ctx.set_material_vec3(base_material, "uSpecularColor", [0.5, 0.5, 0.5])?;

        ctx.set_material_float(base_material, "uShininess", 32.0)?;

        for (index, color) in COLORS.iter().enumerate() {
            let material = ctx.clone_material(base_material)?;

            ctx.set_material_vec4(material, "uTint", *color)?;

            ctx.set_material_float(
                material,
                "uShininess",
                8.0 * 2.0_f32.powi((index % 5) as i32),
            )?;

            let x = (index % 3) as f32 - 1.0;
            let z = (index / 3) as f32 - 1.0;

            let transform = Transform::from_position(Vector3::new(x * 2.0, 0.0, z * 2.0));

            self.objects.push(SceneObject {
                material,
                transform,
                rotating: true,
            });
        }

        let floor_material = base_material;

        ctx.set_material_vec4(floor_material, "uTint", [0.45, 0.45, 0.45, 1.0])?;

        ctx.set_material_vec2(floor_material, "uTiling", [6.0, 6.0])?;

        ctx.set_material_vec3(floor_material, "uSpecularColor", [0.1, 0.1, 0.1])?;

        ctx.set_material_float(floor_material, "uShininess", 8.0)?;

        let floor_transform = Transform {
            position: Vector3::new(0.0, -1.0, 0.0),
            scale: Vector3::new(12.0, 0.2, 12.0),
            ..Transform::IDENTITY
        };

        self.objects.push(SceneObject {
            material: floor_material,
            transform: floor_transform,
            rotating: false,
        });

        ctx.set_uniform_vec3(shader, "uAmbientColor", [1.0, 1.0, 1.0])?;

        ctx.set_uniform_float(shader, "uAmbientIntensity", 0.08)?;

        self.shader = Some(shader);
        self.mesh = Some(mesh);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let delta_time = delta_time.min(0.1);

        self.elapsed_time += delta_time;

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
            self.directional_enabled = !self.directional_enabled;
        }

        if window.input().is_key_pressed(Key::F2) {
            self.point_enabled = !self.point_enabled;
        }

        if window.input().is_key_pressed(Key::F3) {
            self.spot_enabled = !self.spot_enabled;
        }

        if window.input().is_key_pressed(Key::R) {
            self.rotating = !self.rotating;
        }

        if window.input().is_key_pressed(Key::F4) {
            self.camera.set_position(Vector3::new(0.0, 5.0, 9.0));

            self.camera.look_at(Vector3::ZERO, Vector3::UP);

            self.controller.sync_from_camera(&self.camera);
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller
                .update(&mut self.camera, window.input(), delta_time);
        }

        if self.rotating {
            for object in &mut self.objects {
                if object.rotating {
                    object.transform.rotate_y(delta_time * 0.5);

                    object.transform.rotate_x(delta_time * 0.2);
                }
            }
        }

        let angle = self.elapsed_time * 0.6;

        self.point_light.position = Vector3::new(angle.cos() * 4.0, 2.5, angle.sin() * 4.0);

        self.spot_light.position = self.camera.position();

        self.spot_light.direction = self.camera.forward();

        let mut directional_light = self.directional_light;
        let mut point_light = self.point_light;
        let mut spot_light = self.spot_light;

        if !self.directional_enabled {
            directional_light.intensity = 0.0;
        }

        if !self.point_enabled {
            point_light.intensity = 0.0;
        }

        if !self.spot_enabled {
            spot_light.intensity = 0.0;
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

        ctx.set_uniform_vec3(shader, "uCameraPosition", self.camera.position().to_array())?;

        ctx.set_uniform_directional_light(shader, "uDirectionalLight", &directional_light)?;

        ctx.set_uniform_point_light(shader, "uPointLight", &point_light)?;

        ctx.set_uniform_spot_light(shader, "uSpotLight", &spot_light)?;

        for object in &self.objects {
            let model = object.transform.to_matrix();

            let normal_matrix = object
                .transform
                .try_normal_matrix()
                .ok_or(EngineError::InvalidNormalMatrix)?;

            ctx.set_uniform_mat4(shader, "uModel", model.to_array())?;

            ctx.set_uniform_mat3(shader, "uNormalMatrix", normal_matrix.to_array())?;

            ctx.draw_mesh_with_material(mesh, object.material)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Lighting".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        LightingWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
