use engine::{
    BufferUsage, CullMode, DepthFunction, Engine, EngineError, EngineResult, FrontFace, MaterialId,
    Matrix4, MeshId, PolygonMode, RenderState, Transform, Vector3, VertexAttribute, VertexLayout,
    Window, WindowConfig, WindowHandler,
};

const VERTICES: [f32; 144] = [
    -0.5, -0.5, 0.5, 1.0, 0.2, 0.2, 0.5, -0.5, 0.5, 1.0, 0.2, 0.2, 0.5, 0.5, 0.5, 1.0, 0.2, 0.2,
    -0.5, 0.5, 0.5, 1.0, 0.2, 0.2, 0.5, -0.5, -0.5, 0.2, 1.0, 0.2, -0.5, -0.5, -0.5, 0.2, 1.0, 0.2,
    -0.5, 0.5, -0.5, 0.2, 1.0, 0.2, 0.5, 0.5, -0.5, 0.2, 1.0, 0.2, -0.5, -0.5, -0.5, 0.2, 0.4, 1.0,
    -0.5, -0.5, 0.5, 0.2, 0.4, 1.0, -0.5, 0.5, 0.5, 0.2, 0.4, 1.0, -0.5, 0.5, -0.5, 0.2, 0.4, 1.0,
    0.5, -0.5, 0.5, 1.0, 1.0, 0.2, 0.5, -0.5, -0.5, 1.0, 1.0, 0.2, 0.5, 0.5, -0.5, 1.0, 1.0, 0.2,
    0.5, 0.5, 0.5, 1.0, 1.0, 0.2, -0.5, 0.5, 0.5, 0.8, 0.2, 1.0, 0.5, 0.5, 0.5, 0.8, 0.2, 1.0, 0.5,
    0.5, -0.5, 0.8, 0.2, 1.0, -0.5, 0.5, -0.5, 0.8, 0.2, 1.0, -0.5, -0.5, -0.5, 0.2, 1.0, 1.0, 0.5,
    -0.5, -0.5, 0.2, 1.0, 1.0, 0.5, -0.5, 0.5, 0.2, 1.0, 1.0, -0.5, -0.5, 0.5, 0.2, 1.0, 1.0,
];

const INDICES: [u32; 36] = [
    0, 1, 2, 2, 3, 0, 4, 5, 6, 6, 7, 4, 8, 9, 10, 10, 11, 8, 12, 13, 14, 14, 15, 12, 16, 17, 18,
    18, 19, 16, 20, 21, 22, 22, 23, 20,
];

const VERTEX_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/cube.vert.glsl");

const FRAGMENT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/cube.frag.glsl");

struct CubeWindow {
    mesh: Option<MeshId>,
    material: Option<MaterialId>,
    transform: Transform,
    camera: Transform,
}

impl Default for CubeWindow {
    fn default() -> Self {
        Self {
            mesh: None,
            material: None,
            transform: Transform::IDENTITY,
            camera: Transform::from_position(Vector3::new(0.0, 0.0, 3.0)),
        }
    }
}

impl WindowHandler for CubeWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;

        ctx.set_shader_hot_reload(shader, true)?;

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

        let mesh = ctx.create_mesh_with_usage(&VERTICES, &INDICES, &layout, BufferUsage::Static)?;
        let material = ctx.create_material(shader)?;
        let state = RenderState {
            polygon_mode: PolygonMode::Line,
            depth_test: true,
            depth_write: true,
            depth_function: DepthFunction::Less,
            cull_mode: CullMode::Back,
            front_face: FrontFace::CounterClockwise,
            ..RenderState::default()
        };

        ctx.set_material_render_state(material, state)?;
        ctx.set_material_mat4(material, "uModel", Matrix4::IDENTITY.to_array())?;
        ctx.set_material_mat4(material, "uView", Matrix4::IDENTITY.to_array())?;
        ctx.set_material_mat4(material, "uProjection", Matrix4::IDENTITY.to_array())?;

        self.mesh = Some(mesh);
        self.material = Some(material);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;
        let material = self.material.ok_or(EngineError::InvalidGraphicsResource)?;

        self.transform.rotate_x(30.0_f32.to_radians() * delta_time);
        self.transform.rotate_y(45.0_f32.to_radians() * delta_time);

        let model = self.transform.to_matrix();

        let Some(view) = self.camera.try_inverse_matrix() else {
            return Ok(());
        };

        let mut ctx = window.render_context();

        let Some(projection) =
            Matrix4::perspective(60.0_f32.to_radians(), ctx.aspect_ratio(), 0.1, 100.0)
        else {
            return Ok(());
        };

        ctx.set_material_mat4(material, "uModel", model.to_array())?;
        ctx.set_material_mat4(material, "uView", view.to_array())?;
        ctx.set_material_mat4(material, "uProjection", projection.to_array())?;
        ctx.draw_mesh_with_material(mesh, material)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Cube".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        CubeWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
