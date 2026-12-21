use engine::{
    BloomConfig, Engine, EngineError, EngineResult, HdrConfig, HdrRenderGraph, MeshId, ShaderId,
    VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = r#"
#version 430 core

layout(location = 0) in vec3 aPosition;

void main() {
    gl_Position = vec4(aPosition, 1.0);
}
"#;

const FRAGMENT_SHADER: &str = r#"
#version 430 core

out vec4 FragColor;

void main() {
    FragColor = vec4(6.0, 2.0, 0.4, 1.0);
}
"#;

#[derive(Default)]
struct RenderGraphExample {
    graph: Option<HdrRenderGraph>,
    mesh: Option<MeshId>,
    shader: Option<ShaderId>,
    printed: bool,
}

impl WindowHandler for RenderGraphExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let vertices = [-0.5, -0.5, 0.0, 0.5, -0.5, 0.0, 0.0, 0.5, 0.0];

        let indices = [0, 1, 2];

        let layout = VertexLayout {
            stride: 12,
            attributes: vec![VertexAttribute {
                location: 0,
                components: 3,
                offset: 0,
            }],
        };

        self.mesh = Some(ctx.create_mesh(&vertices, &indices, &layout)?);

        self.shader = Some(ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?);

        let graph = HdrRenderGraph::new(&mut ctx, HdrConfig::default(), BloomConfig::default())
            .map_err(|error| {
                eprintln!("{error}");
                EngineError::InvalidGraphicsResource
            })?;

        println!("Render passes: {}", graph.compiled().pass_count(),);

        println!("Logical resources: {}", graph.graph().resource_count(),);

        println!(
            "Physical allocations: {}",
            graph.compiled().allocation_count(),
        );

        println!(
            "Saved allocations: {}",
            graph.compiled().saved_allocations(),
        );

        for pass_id in graph.compiled().execution_order() {
            if let Some(pass) = graph.graph().pass(*pass_id) {
                println!("Pass: {}", pass.name());
            }
        }

        self.graph = Some(graph);

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let graph = self
            .graph
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        graph
            .render(&mut ctx, |ctx| ctx.draw_mesh(mesh, shader))
            .map_err(|error| {
                eprintln!("{error}");
                EngineError::InvalidGraphicsResource
            })?;

        if !self.printed && graph.executor().pool().allocation_count() > 0 {
            let executor = graph.executor();
            let pool = executor.pool();

            println!("GPU allocations: {}", pool.allocation_count(),);

            println!("Executed passes: {}", executor.executor().executed_passes(),);

            self.printed = true;
        }

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();

        if let Some(mut graph) = self.graph.take()
            && let Err(error) = graph.destroy(&mut ctx)
        {
            eprintln!("{error}");
        }

        if let Some(mesh) = self.mesh.take()
            && let Err(error) = ctx.delete_mesh(mesh)
        {
            eprintln!("{error}");
        }

        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("{error}");
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - GPU Render Graph".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        RenderGraphExample::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
