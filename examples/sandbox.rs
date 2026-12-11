use iron::{Engine, EngineError, EngineResult, MeshId, ShaderId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler};

const VERTICES: [f32; 12] = [
    -0.8,  0.6, 0.0,
     0.8,  0.6, 0.0,
     0.8, -0.6, 0.0,
    -0.8, -0.6, 0.0
];

const INDICES: [u32; 6] = [
    0, 2, 1,
    0, 3, 2,
];

const COLORS: [[f32; 3]; 4] = [
    [1.0, 0.2, 0.2],
    [0.2, 1.0, 0.2],
    [0.2, 0.2, 1.0],
    [1.0, 1.0, 0.2],
];

const VERTEX_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/uniform_arrays.vert.glsl");
const FRAGMENT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/uniform_arrays.frag.glsl");


#[derive(Default)]
struct UniformArrayWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    elapsed_time: f32
}

impl WindowHandler for UniformArrayWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let layout = VertexLayout::new(12, vec![
            VertexAttribute { location: 0, components: 3, offset: 0 }
        ]);
        let mesh = ctx.create_mesh(&VERTICES, &INDICES, &layout)?;

        ctx.set_uniform_vec3_array(shader, "uColors", &COLORS)?;

        self.shader = Some(shader);
        self.mesh = Some(mesh);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.elapsed_time += delta_time;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let wave = self.elapsed_time.sin() * 0.5 + 0.5;
        let colors = [ [wave, 1.0, 1.0 - wave], [1.0 - wave, wave, 1.0] ];

        let mut ctx = window.render_context();
        
        ctx.set_uniform_vec3_array(shader, "uColors[1]", &colors)?;
        ctx.draw_mesh(mesh, shader)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(WindowConfig { title: "Iron Engine - Uniform Arrays".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, UniformArrayWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}