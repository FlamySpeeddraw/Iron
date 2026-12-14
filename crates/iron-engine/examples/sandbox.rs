use engine::{
    Engine, EngineError, EngineResult, MaterialId, MeshId, PolygonMode, RenderState, ShaderId,
    VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTICES: [f32; 12] = [
    -0.5, 0.5, 0.0, 0.5, 0.5, 0.0, 0.5, -0.5, 0.0, -0.5, -0.5, 0.0,
];

const INDICES: [u32; 6] = [0, 2, 1, 0, 3, 2];

const VERTEX_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/shaders/material.vert.glsl"
);
const FRAGMENT_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/shaders/material.frag.glsl"
);

#[derive(Default)]
struct MaterialWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    red_material: Option<MaterialId>,
    green_material: Option<MaterialId>,
    blue_material: Option<MaterialId>,
    elapsed_time: f32,
}

impl WindowHandler for MaterialWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;

        ctx.set_shader_hot_reload(shader, true)?;

        let layout = VertexLayout::new(
            12,
            vec![VertexAttribute {
                location: 0,
                components: 3,
                offset: 0,
            }],
        );
        let mesh = ctx.create_mesh(&VERTICES, &INDICES, &layout)?;
        let red = ctx.create_material(shader)?;

        ctx.set_material_vec4(red, "uColor", [1.0, 0.1, 0.1, 1.0])?;
        ctx.set_material_float(red, "uScale", 0.5)?;
        ctx.set_material_vec2(red, "uOffset", [-0.75, 0.0])?;

        let green = ctx.clone_material(red)?;

        ctx.set_material_vec4(green, "uColor", [0.1, 1.0, 0.2, 1.0])?;
        ctx.set_material_vec2(green, "uOffset", [0.0, 0.0])?;

        let blue = ctx.clone_material(red)?;

        ctx.set_material_vec4(blue, "uColor", [0.2, 0.4, 1.0, 1.0])?;
        ctx.set_material_vec2(blue, "uOffset", [0.75, 0.0])?;

        ctx.set_material_render_state(
            blue,
            RenderState {
                polygon_mode: PolygonMode::Line,
                ..Default::default()
            },
        )?;

        self.shader = Some(shader);
        self.mesh = Some(mesh);
        self.red_material = Some(red);
        self.green_material = Some(green);
        self.blue_material = Some(blue);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.elapsed_time += delta_time;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;
        let red = self
            .red_material
            .ok_or(EngineError::InvalidGraphicsResource)?;
        let green = self
            .green_material
            .ok_or(EngineError::InvalidGraphicsResource)?;
        let blue = self
            .blue_material
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let mut ctx = window.render_context();
        let aspect_ratio = ctx.aspect_ratio();

        ctx.set_uniform_float(shader, "uAspectRatio", aspect_ratio)?;

        let offset_y = self.elapsed_time.sin() * 0.35;

        ctx.set_material_vec2(green, "uOffset", [0.0, offset_y])?;

        ctx.draw_mesh_with_material(mesh, red)?;
        ctx.draw_mesh_with_material(mesh, green)?;
        ctx.draw_mesh_with_material(mesh, blue)?;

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
            title: "Iron Engine - Materials".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        MaterialWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
