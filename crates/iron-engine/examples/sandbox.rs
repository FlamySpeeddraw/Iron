use engine::{
    Engine, EngineError, EngineResult, FullscreenTriangle, HdrPipeline, Key, ShaderId, Window,
    WindowConfig, WindowHandler,
};

const VERTEX_SOURCE: &str = include_str!("../assets/shaders/post_processing/fullscreen.vert.glsl");

const FRAGMENT_SOURCE: &str = r#"
#version 330 core

in vec2 vTexCoord;

uniform float uAspect;

out vec4 FragColor;

const float INTENSITIES[8] = float[](
    0.1,
    0.5,
    1.0,
    2.0,
    4.0,
    8.0,
    16.0,
    32.0
);

void main()
{
    vec2 position = vTexCoord * 2.0 - 1.0;

    position.x *= uAspect;

    float scale = min(1.0, uAspect / 1.8);

    position /= scale;

    vec3 color = vec3(0.015);

    for (int i = 0; i < 8; ++i)
    {
        int row = i / 4;
        int column = i % 4;

        vec2 center = vec2(
            (float(column) - 1.5) * 0.8,
            (0.5 - float(row)) * 0.85
        );

        vec2 local = (position - center) / 0.32;

        float distanceSquared = dot(local, local);

        if (distanceSquared <= 1.0)
        {
            float z = sqrt(
                max(1.0 - distanceSquared, 0.0)
            );

            vec3 normal = vec3(local, z);

            vec3 lightDirection = normalize(
                vec3(-0.4, 0.6, 1.0)
            );

            float lighting = 0.04 + 0.96 * max(
                dot(normal, lightDirection),
                0.0
            );

            vec3 baseColor = vec3(
                1.0,
                0.65,
                0.25
            );

            color = baseColor
                * INTENSITIES[i]
                * lighting;
        }
    }

    FragColor = vec4(color, 1.0);
}
"#;

struct HdrExample {
    pipeline: Option<HdrPipeline>,
    triangle: Option<FullscreenTriangle>,
    shader: Option<ShaderId>,
}

impl HdrExample {
    fn new() -> Self {
        Self {
            pipeline: None,
            triangle: None,
            shader: None,
        }
    }

    fn update_input(&mut self, window: &mut Window) -> EngineResult<()> {
        if window.input().is_key_pressed(Key::Escape) {
            window.close();
        }

        let pipeline = self
            .pipeline
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if window.input().is_key_pressed(Key::F1) {
            pipeline.next_tone_mapping();

            println!("Tone Mapping: {}", pipeline.tone_mapping().name(),);
        }

        if window.input().is_key_pressed(Key::F2) {
            pipeline.set_tone_mapping_enabled(!pipeline.tone_mapping_enabled());

            println!("Tone Mapping enabled: {}", pipeline.tone_mapping_enabled(),);
        }

        if window.input().is_key_pressed(Key::F3) {
            pipeline.set_gamma_correction_enabled(!pipeline.gamma_correction_enabled());

            println!("Gamma Correction: {}", pipeline.gamma_correction_enabled(),);
        }

        if window.input().is_key_pressed(Key::Up) {
            let exposure = (pipeline.exposure() * 1.25).min(32.0);

            pipeline.set_exposure(exposure)?;

            println!("Exposure: {exposure:.3}");
        }

        if window.input().is_key_pressed(Key::Down) {
            let exposure = (pipeline.exposure() / 1.25).max(0.01);

            pipeline.set_exposure(exposure)?;

            println!("Exposure: {exposure:.3}");
        }

        if window.input().is_key_pressed(Key::R) {
            pipeline.set_config(Default::default())?;

            println!("HDR configuration reset");
        }

        Ok(())
    }
}

impl WindowHandler for HdrExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let (width, height) = ctx.framebuffer_size();

        self.pipeline = Some(HdrPipeline::new(
            &mut ctx,
            width.max(1) as u32,
            height.max(1) as u32,
        )?);

        self.triangle = Some(FullscreenTriangle::new(&mut ctx)?);

        self.shader = Some(ctx.create_shader(VERTEX_SOURCE, FRAGMENT_SOURCE)?);

        println!("F1: Next Tone Mapping");
        println!("F2: Toggle Tone Mapping");
        println!("F3: Toggle Gamma Correction");
        println!("Up: Increase Exposure");
        println!("Down: Decrease Exposure");
        println!("R: Reset HDR Configuration");
        println!("Escape: Exit");

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        self.update_input(window)?;

        let pipeline = self
            .pipeline
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let triangle = self
            .triangle
            .as_ref()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let mut ctx = window.render_context();

        pipeline.render(&mut ctx, |ctx| {
            let aspect = ctx.viewport_aspect_ratio();

            ctx.set_uniform_float(shader, "uAspect", aspect)?;

            triangle.draw(ctx, shader)
        })
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();

        if let Some(mut pipeline) = self.pipeline.take()
            && let Err(error) = pipeline.destroy(&mut ctx)
        {
            eprintln!("{error}");
        }

        if let Some(mut triangle) = self.triangle.take()
            && let Err(error) = triangle.destroy(&mut ctx)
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
            title: "Iron Engine - HDR".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        HdrExample::new(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
