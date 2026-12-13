use iron::{BufferUsage, Engine, EngineError, EngineResult, MeshId, OpenGlVersion, ShaderId, ShaderStorageBufferId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler};

const VERTICES: [f32; 12] = [
    -0.8,  0.6, 0.0,
     0.8,  0.6, 0.0,
     0.8, -0.6, 0.0,
    -0.8, -0.6, 0.0,
];

const INDICES: [u32; 6] = [
    0, 2, 1,
    0, 3, 2,
];

const COLOR_COUNT: usize = 32;

const STORAGE_BINDING: u32 = 0;

const VERTEX_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/ssbo.vert.glsl");
const FRAGMENT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders/ssbo.frag.glsl");


#[derive(Default)]
struct HotReloadWindow {
    shader: Option<ShaderId>,
    mesh: Option<MeshId>,
    storage_buffer: Option<ShaderStorageBufferId>,
    elapsed_time: f32
}

impl WindowHandler for HotReloadWindow {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let capabilities = ctx.capabilities();

        if !capabilities.supports_ssbo {
            return Err(EngineError::UnsupportedGraphicsFeature { feature: "SSBO" });
        }

        let shader = ctx.create_shader_from_files(VERTEX_PATH, FRAGMENT_PATH)?;
        let layout = VertexLayout::new(12, vec![
            VertexAttribute { location: 0, components: 3, offset: 0 }
        ]);
        let mesh = ctx.create_mesh(&VERTICES, &INDICES, &layout)?;
        let size = COLOR_COUNT * 4 * std::mem::size_of::<f32>();
        let storage_buffer = ctx.create_shader_storage_buffer(size, BufferUsage::Dynamic)?;
        let initial_colors = [1.0f32; COLOR_COUNT * 4];

        ctx.update_shader_storage_buffer_f32(storage_buffer, 0, &initial_colors)?;
        ctx.bind_shader_storage_buffer(storage_buffer, STORAGE_BINDING)?;

        self.shader = Some(shader);
        self.mesh = Some(mesh);
        self.storage_buffer = Some(storage_buffer);

        Ok(())
    }


    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.elapsed_time += delta_time;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;
        let storage_buffer = self.storage_buffer.ok_or(EngineError::InvalidGraphicsResource)?;
        let mut colors = [[0.0f32; 4]; COLOR_COUNT];

        for (index, color) in colors.iter_mut().enumerate() {
            let phase = self.elapsed_time + index as f32;

            *color = [
                phase.sin() * 0.5 + 0.5,
                (phase + 2.0).sin() * 0.5 + 0.5,
                (phase + 4.0).sin() * 0.5 + 0.5,
                1.0,
            ];
        }

        let mut ctx = window.render_context();

        ctx.update_shader_storage_buffer_f32(storage_buffer, 0, colors.as_flattened())?;
        ctx.draw_mesh(mesh, shader)?;

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        println!("Window {} destroyed", window.id());
    }
}


fn main() -> EngineResult<()> {
    let mut engine = Engine::with_opengl_version(OpenGlVersion::V4_3)?;

    engine.create_window(WindowConfig { title: "Iron Engine - Shader storage buffer".into(), clear_color: [0.08, 0.08, 0.1, 1.0], ..Default::default() }, HotReloadWindow::default())?;
    engine.run(|_dt| {})?;

    Ok(())
}