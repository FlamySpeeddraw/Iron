use engine::{
    Engine, EngineError, EngineResult, Key, MeshId, PostProcessEffect, PostProcessPipeline,
    ShaderId, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX_SOURCE: &str = r#"
#version 330 core

layout(location = 0) in vec3 aPosition;

uniform float uTime;
uniform vec2 uOffset;
uniform float uAspect;

out vec3 vPosition;

void main()
{
    float angleX = uTime * 0.7 + uOffset.x;
    float angleY = uTime * 0.9 + uOffset.y;

    float cx = cos(angleX);
    float sx = sin(angleX);
    float cy = cos(angleY);
    float sy = sin(angleY);

    mat3 rotationX = mat3(
        1.0, 0.0, 0.0,
        0.0, cx, sx,
        0.0, -sx, cx
    );

    mat3 rotationY = mat3(
        cy, 0.0, -sy,
        0.0, 1.0, 0.0,
        sy, 0.0, cy
    );

    vec3 position = rotationY
        * rotationX
        * aPosition
        * 0.22;

    position.xy += uOffset;

    position.x /= max(uAspect, 0.0001);

    vPosition = aPosition;

    gl_Position = vec4(position, 1.0);
}
"#;

const FRAGMENT_SOURCE: &str = r#"
#version 330 core

in vec3 vPosition;

uniform vec3 uColor;

out vec4 FragColor;

void main()
{
    vec3 normal = normalize(
        cross(
            dFdx(vPosition),
            dFdy(vPosition)
        )
    );

    vec3 lightDirection = normalize(
        vec3(0.5, 1.0, 0.8)
    );

    float lighting = 0.25 + 0.75 * max(
        dot(normal, lightDirection),
        0.0
    );

    FragColor = vec4(
        uColor * lighting,
        1.0
    );
}
"#;

const VERTICES: [f32; 24] = [
    -0.5, -0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, -0.5, -0.5, 0.5, -0.5, -0.5, -0.5, 0.5, 0.5, -0.5,
    0.5, 0.5, 0.5, 0.5, -0.5, 0.5, 0.5,
];

const INDICES: [u32; 36] = [
    0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5, 3, 7, 6, 3, 6, 2, 0, 1,
    5, 0, 5, 4,
];

const EFFECT_KEYS: [Key; 5] = [Key::F1, Key::F2, Key::F3, Key::F4, Key::F5];

struct PostProcessingExample {
    pipeline: Option<PostProcessPipeline>,
    mesh: Option<MeshId>,
    shader: Option<ShaderId>,
    elapsed: f32,
    paused: bool,
}

impl PostProcessingExample {
    fn new() -> Self {
        Self {
            pipeline: None,
            mesh: None,
            shader: None,
            elapsed: 0.0,
            paused: false,
        }
    }

    fn initialize_pipeline(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let (width, height) = ctx.framebuffer_size();

        let pipeline =
            PostProcessPipeline::new(&mut ctx, width.max(1) as u32, height.max(1) as u32)?;

        self.pipeline = Some(pipeline);

        let pipeline = self
            .pipeline
            .as_mut()
            .ok_or(EngineError::PostProcessPipelineDestroyed)?;

        for effect in PostProcessEffect::ALL {
            let index = pipeline.add_effect(&mut ctx, effect)?;

            pipeline.set_pass_enabled(index, false)?;
        }

        Ok(())
    }

    fn initialize_geometry(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let layout = VertexLayout::new(
            12,
            vec![VertexAttribute {
                location: 0,
                components: 3,
                offset: 0,
            }],
        );

        self.mesh = Some(ctx.create_mesh(&VERTICES, &INDICES, &layout)?);

        self.shader = Some(ctx.create_shader(VERTEX_SOURCE, FRAGMENT_SOURCE)?);

        Ok(())
    }

    fn update_input(&mut self, window: &mut Window) -> EngineResult<()> {
        if window.input().is_key_pressed(Key::Escape) {
            window.close();
        }

        if window.input().is_key_pressed(Key::Space) {
            self.paused = !self.paused;
        }

        let pipeline = self
            .pipeline
            .as_mut()
            .ok_or(EngineError::PostProcessPipelineDestroyed)?;

        for (index, key) in EFFECT_KEYS.iter().copied().enumerate() {
            if window.input().is_key_pressed(key) {
                pipeline.toggle_pass(index)?;

                println!(
                    "{}: {}",
                    PostProcessEffect::ALL[index].name(),
                    pipeline.pass(index)?.is_enabled(),
                );
            }
        }

        if window.input().is_key_pressed(Key::F6) {
            pipeline.toggle();

            println!("Post-processing: {}", pipeline.is_enabled(),);
        }

        if window.input().is_key_pressed(Key::F7) {
            for index in 0..pipeline.pass_count() {
                pipeline.set_pass_enabled(index, false)?;
            }
        }

        Ok(())
    }

    fn render_scene(&mut self, window: &mut Window) -> EngineResult<()> {
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let pipeline = self
            .pipeline
            .as_mut()
            .ok_or(EngineError::PostProcessPipelineDestroyed)?;

        let elapsed = self.elapsed;

        let mut ctx = window.render_context();

        pipeline.render(&mut ctx, |ctx| {
            let aspect = ctx.viewport_aspect_ratio();

            ctx.set_uniform_float(shader, "uTime", elapsed)?;

            ctx.set_uniform_float(shader, "uAspect", aspect)?;

            let scale = aspect.min(1.0);

            for row in 0..5 {
                for column in 0..5 {
                    let x = column as f32 / 4.0;
                    let y = row as f32 / 4.0;

                    let offset = [
                        (column as f32 - 2.0) * 0.36 * scale,
                        (row as f32 - 2.0) * 0.36,
                    ];

                    let color = [0.2 + x * 0.8, 0.2 + y * 0.8, 1.0 - x * 0.6];

                    ctx.set_uniform_vec2(shader, "uOffset", offset)?;

                    ctx.set_uniform_vec3(shader, "uColor", color)?;

                    ctx.draw_mesh(mesh, shader)?;
                }
            }

            Ok(())
        })
    }
}

impl WindowHandler for PostProcessingExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        self.initialize_geometry(window)?;
        self.initialize_pipeline(window)?;

        println!("F1: Grayscale");
        println!("F2: Inversion");
        println!("F3: Gaussian Blur");
        println!("F4: Edge Detection");
        println!("F5: Vignette");
        println!("F6: Toggle Post-processing");
        println!("F7: Reset Effects");
        println!("Space: Pause Animation");
        println!("Escape: Exit");

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.update_input(window)?;

        if !self.paused {
            self.elapsed += delta_time;
        }

        self.render_scene(window)
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();

        if let Some(mut pipeline) = self.pipeline.take()
            && let Err(error) = pipeline.destroy(&mut ctx)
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
            title: "Iron Engine - Post-processing".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        PostProcessingExample::new(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
