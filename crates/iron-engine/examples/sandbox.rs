use engine::{
    Camera, CameraController, CullMode, CursorMode,
    Engine, EngineError, EngineResult, FpsCameraController,
    Key, Matrix4, MeshId, Projection, RenderState,
    ShaderId, Vector3, VertexAttribute, VertexLayout,
    Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/shaders/cube.vert.glsl"
);

const FRAGMENT_SHADER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/shaders/cube.frag.glsl"
);

fn cube_geometry() -> (Vec<f32>, Vec<u32>) {
    let positions = [
        [-0.5, -0.5, -0.5],
        [ 0.5, -0.5, -0.5],
        [ 0.5,  0.5, -0.5],
        [-0.5,  0.5, -0.5],
        [-0.5, -0.5,  0.5],
        [ 0.5, -0.5,  0.5],
        [ 0.5,  0.5,  0.5],
        [-0.5,  0.5,  0.5],
    ];

    let faces = [
        ([4, 5, 6, 7], [1.0, 0.2, 0.2]),
        ([1, 0, 3, 2], [0.2, 1.0, 0.2]),
        ([0, 4, 7, 3], [0.2, 0.4, 1.0]),
        ([5, 1, 2, 6], [1.0, 1.0, 0.2]),
        ([7, 6, 2, 3], [0.8, 0.2, 1.0]),
        ([0, 1, 5, 4], [0.2, 1.0, 1.0]),
    ];

    let mut vertices = Vec::with_capacity(144);
    let mut indices = Vec::with_capacity(36);

    for (face_index, (corners, color))
        in faces.into_iter().enumerate()
    {
        for corner in corners {
            vertices.extend_from_slice(
                &positions[corner],
            );

            vertices.extend_from_slice(&color);
        }

        let base = face_index as u32 * 4;

        indices.extend_from_slice(&[
            base,
            base + 1,
            base + 2,
            base + 2,
            base + 3,
            base,
        ]);
    }

    (vertices, indices)
}

struct CameraWindow {
    mesh: Option<MeshId>,
    shader: Option<ShaderId>,
    camera: Camera,
    controller: FpsCameraController,
    models: Vec<Matrix4>,
}

impl Default for CameraWindow {
    fn default() -> Self {
        let mut camera = Camera::default();

        assert!(camera.set_position(
            Vector3::new(0.0, 3.0, 9.0),
        ));

        assert!(camera.look_at(
            Vector3::ZERO,
            Vector3::UP,
        ));

        let mut controller =
            FpsCameraController::default();

        assert!(controller.sync_from_camera(&camera));

        let mut models = Vec::with_capacity(25);

        for x in -2..=2 {
            for z in -2..=2 {
                let position = Vector3::new(
                    x as f32 * 2.0,
                    0.0,
                    z as f32 * 2.0,
                );

                models.push(
                    Matrix4::from_translation(position),
                );
            }
        }

        Self {
            mesh: None,
            shader: None,
            camera,
            controller,
            models,
        }
    }
}

impl WindowHandler for CameraWindow {
    fn on_init(
        &mut self,
        window: &mut Window,
    ) -> EngineResult<()> {
        window.set_cursor_mode(CursorMode::Disabled);

        let mut ctx = window.render_context();

        let shader = ctx.create_shader_from_files(
            VERTEX_SHADER,
            FRAGMENT_SHADER,
        )?;

        ctx.set_shader_hot_reload(shader, true)?;

        let (vertices, indices) = cube_geometry();

        let layout = VertexLayout::new(
            24,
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
            ],
        );

        let mesh = ctx.create_mesh(
            &vertices,
            &indices,
            &layout,
        )?;

        ctx.set_render_state(RenderState {
            cull_mode: CullMode::Back,
            depth_test: true,
            depth_write: true,
            ..RenderState::default()
        });

        self.mesh = Some(mesh);
        self.shader = Some(shader);

        Ok(())
    }

    fn on_render(
        &mut self,
        window: &mut Window,
        delta_time: f32,
    ) -> EngineResult<()> {
        let mesh = self.mesh.ok_or(
            EngineError::InvalidGraphicsResource,
        )?;

        let shader = self.shader.ok_or(
            EngineError::InvalidGraphicsResource,
        )?;

        let input = window.input();

        let close = input.is_key_pressed(Key::Escape);
        let toggle_cursor = input.is_key_pressed(Key::Tab);
        let perspective = input.is_key_pressed(Key::F1);
        let orthographic = input.is_key_pressed(Key::F2);
        let reset = input.is_key_pressed(Key::R);

        if close {
            window.close();
            return Ok(());
        }

        if toggle_cursor {
            let mode = if window.cursor_mode()
                == CursorMode::Disabled
            {
                CursorMode::Normal
            } else {
                CursorMode::Disabled
            };

            window.set_cursor_mode(mode);
        }

        if perspective {
            self.camera.set_projection(
                Projection::perspective(
                    60.0_f32.to_radians(),
                    0.1,
                    1000.0,
                ),
            );
        }

        if orthographic {
            self.camera.set_projection(
                Projection::orthographic(
                    15.0,
                    0.1,
                    1000.0,
                ),
            );
        }

        if reset {
            self.camera.set_position(
                Vector3::new(0.0, 3.0, 9.0),
            );

            self.camera.look_at(
                Vector3::ZERO,
                Vector3::UP,
            );

            self.controller.sync_from_camera(
                &self.camera,
            );
        }

        if window.cursor_mode() == CursorMode::Disabled {
            self.controller.update(
                &mut self.camera,
                window.input(),
                delta_time.min(0.1),
            );
        }

        let mut ctx = window.render_context();

        if !self.camera.set_aspect_ratio(
            ctx.aspect_ratio(),
        ) {
            return Ok(());
        }

        ctx.set_uniform_mat4(
            shader,
            "uView",
            self.camera.view_matrix().to_array(),
        )?;

        ctx.set_uniform_mat4(
            shader,
            "uProjection",
            self.camera.projection_matrix().to_array(),
        )?;

        for model in &self.models {
            ctx.set_uniform_mat4(
                shader,
                "uModel",
                model.to_array(),
            )?;

            ctx.draw_mesh(mesh, shader)?;
        }

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Camera".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        CameraWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
