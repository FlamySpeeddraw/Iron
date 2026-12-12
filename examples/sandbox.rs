use iron::{BufferUsage, Engine, EngineError, EngineResult, MeshId, ShaderId, UniformBufferId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler};

const VERTICES: [f32; 12] = [
    -0.25,  0.25, 0.0,
     0.25,  0.25, 0.0,
     0.25, -0.25, 0.0,
    -0.25, -0.25, 0.0,
];

const INDICES: [u32; 6] = [
    0, 2, 1,
    0, 3, 2,
];

const SCENE_BINDING: u32 = 0;

const SCENE_BUFFER_SIZE: usize = 32;

const VERTEX_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/uniform_buffer.vert.glsl");
const FRAGMENT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/uniform_buffer.frag.glsl");


#[derive(Default)]
struct UniformBufferWindow {
    shader_a: Option<ShaderId>,
    shader_b: Option<ShaderId>,
    mesh: Option<MeshId>,
    scene_buffer: Option<UniformBufferId>,
    elapsed_time: f32
}

impl WindowHandler for UniformBufferWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader_a = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let shader_b = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let layout = VertexLayout::new(12, vec![
            VertexAttribute { location: 0, components: 3, offset: 0 }
        ]);
        let mesh = ctx.create_mesh(&VERTICES, &INDICES, &layout)?;

        let scene_buffer = ctx.create_uniform_buffer(SCENE_BUFFER_SIZE, BufferUsage::Dynamic)?;
        let initial_data = [
            0.0, 0.0, 1.0, 0.0,
            1.0, 0.0, 0.0, 1.0,
        ];

        ctx.update_uniform_buffer_f32(scene_buffer, 0, &initial_data)?;
        ctx.bind_uniform_buffer(scene_buffer, SCENE_BINDING)?;
        ctx.bind_uniform_block(shader_a, "Scene", SCENE_BINDING)?;
        ctx.bind_uniform_block(shader_b, "Scene", SCENE_BINDING)?;

        ctx.set_uniform_float(shader_a, "uOffsetX", -0.5)?;
        ctx.set_uniform_float(shader_b, "uOffsetX", 0.5)?;

        self.shader_a = Some(shader_a);
        self.shader_b = Some(shader_b);
        self.mesh = Some(mesh);
        self.scene_buffer = Some(scene_buffer);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.elapsed_time += delta_time;

        let time = self.elapsed_time;

        let shader_a = self.shader_a.ok_or(EngineError::InvalidGraphicsResource)?;
        let shader_b = self.shader_b.ok_or(EngineError::InvalidGraphicsResource)?;

        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let scene_buffer = self.scene_buffer.ok_or(EngineError::InvalidGraphicsResource)?;

        let data: [f32; 8] = [
            time.sin() * 0.15,
            time.cos() * 0.2,
            0.8,
            0.0,
            time.sin() * 0.5 + 0.5,
            (time + 2.0).sin() * 0.5 + 0.5,
            (time + 4.0).sin() * 0.5 + 0.5,
            1.0,
        ];

        let mut ctx = window.render_context();

        ctx.update_uniform_buffer_f32(scene_buffer, 0, &data)?;
        ctx.draw_mesh(mesh, shader_a)?;
        ctx.draw_mesh(mesh, shader_b)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(WindowConfig { title: "Iron Engine - Uniform Buffers".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, UniformBufferWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}