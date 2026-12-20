use engine::{
    Bloom, BloomConfig, Engine, EngineError, EngineResult, FullscreenTriangle, HdrPipeline, Key,
    ShaderId, Window, WindowConfig, WindowHandler,
};

const VERTEX_SOURCE: &str = include_str!("../assets/shaders/post_processing/fullscreen.vert.glsl");

const FRAGMENT_SOURCE: &str = r#"
#version 330 core

in vec2 vTexCoord;

uniform float uAspect;
uniform float uTime;

out vec4 FragColor;

float segmentDistance(
    vec2 position,
    vec2 start,
    vec2 end
)
{
    vec2 offset = position - start;
    vec2 segment = end - start;

    float t = clamp(
        dot(offset, segment)
        / dot(segment, segment),
        0.0,
        1.0
    );

    return length(offset - segment * t);
}

float circleMask(
    vec2 position,
    vec2 center,
    float radius
)
{
    float distanceFromCenter = length(
        position - center
    );

    float aa = max(fwidth(distanceFromCenter), 0.0001);

    return 1.0 - smoothstep(
        radius - aa,
        radius + aa,
        distanceFromCenter
    );
}

float ringMask(
    vec2 position,
    vec2 center,
    float radius,
    float thickness
)
{
    float distanceFromRing = abs(
        length(position - center) - radius
    );

    float aa = max(fwidth(distanceFromRing), 0.0001);

    return 1.0 - smoothstep(
        thickness - aa,
        thickness + aa,
        distanceFromRing
    );
}

float lineMask(
    vec2 position,
    vec2 start,
    vec2 end,
    float thickness
)
{
    float distanceFromLine = segmentDistance(
        position,
        start,
        end
    );

    float aa = max(fwidth(distanceFromLine), 0.0001);

    return 1.0 - smoothstep(
        thickness - aa,
        thickness + aa,
        distanceFromLine
    );
}

void main()
{
    vec2 position = vTexCoord * 2.0 - 1.0;

    position.x *= uAspect;

    float scale = min(1.0, uAspect / 1.6);

    position /= max(scale, 0.0001);

    vec3 color = vec3(0.008, 0.012, 0.025);

    vec2 grid = abs(
        fract(position * 5.0) - 0.5
    );

    float gridMask = smoothstep(
        0.47,
        0.49,
        max(grid.x, grid.y)
    );

    color += vec3(0.025) * gridMask;

    const vec3 COLORS[5] = vec3[](
        vec3(0.1, 0.4, 1.0),
        vec3(0.1, 1.0, 0.4),
        vec3(1.0, 0.7, 0.1),
        vec3(1.0, 0.1, 0.2),
        vec3(0.8, 0.1, 1.0)
    );

    const float INTENSITIES[5] = float[](
        0.5,
        1.0,
        2.0,
        5.0,
        12.0
    );

    for (int i = 0; i < 5; ++i)
    {
        vec2 center = vec2(
            (float(i) - 2.0) * 0.52,
            0.42
        );

        float mask = circleMask(
            position,
            center,
            0.13
        );

        vec2 local = (position - center) / 0.13;

        float z = sqrt(
            max(1.0 - dot(local, local), 0.0)
        );

        vec3 normal = normalize(
            vec3(local, z)
        );

        float lighting = 0.2 + 0.8 * max(
            dot(
                normal,
                normalize(vec3(-0.4, 0.6, 1.0))
            ),
            0.0
        );

        vec3 sphere = COLORS[i]
            * INTENSITIES[i]
            * lighting;

        color = mix(color, sphere, mask);
    }

    float pulse = 0.75
        + 0.25 * sin(uTime * 2.0);

    float ring = ringMask(
        position,
        vec2(-0.8, -0.35),
        0.25,
        0.012
    );

    color += vec3(0.1, 0.5, 1.0)
        * ring * 8.0 * pulse;

    float triangle = 0.0;

    triangle += lineMask(
        position,
        vec2(0.0, -0.08),
        vec2(-0.25, -0.58),
        0.012
    );

    triangle += lineMask(
        position,
        vec2(-0.25, -0.58),
        vec2(0.25, -0.58),
        0.012
    );

    triangle += lineMask(
        position,
        vec2(0.25, -0.58),
        vec2(0.0, -0.08),
        0.012
    );

    color += vec3(1.0, 0.1, 0.4)
        * clamp(triangle, 0.0, 1.0)
        * 6.0;

    float square = 0.0;

    square += lineMask(
        position,
        vec2(0.6, -0.15),
        vec2(1.0, -0.15),
        0.012
    );

    square += lineMask(
        position,
        vec2(1.0, -0.15),
        vec2(1.0, -0.55),
        0.012
    );

    square += lineMask(
        position,
        vec2(1.0, -0.55),
        vec2(0.6, -0.55),
        0.012
    );

    square += lineMask(
        position,
        vec2(0.6, -0.55),
        vec2(0.6, -0.15),
        0.012
    );

    color += vec3(0.1, 1.0, 0.5)
        * clamp(square, 0.0, 1.0)
        * 4.0;

    FragColor = vec4(color, 1.0);
}
"#;

struct BloomExample {
    hdr: Option<HdrPipeline>,
    bloom: Option<Bloom>,
    triangle: Option<FullscreenTriangle>,
    shader: Option<ShaderId>,
    elapsed: f32,
    paused: bool,
}

impl BloomExample {
    fn new() -> Self {
        Self {
            hdr: None,
            bloom: None,
            triangle: None,
            shader: None,
            elapsed: 0.0,
            paused: false,
        }
    }

    fn update_input(&mut self, window: &mut Window) -> EngineResult<()> {
        if window.input().is_key_pressed(Key::Escape) {
            window.close();
        }

        if window.input().is_key_pressed(Key::Space) {
            self.paused = !self.paused;
        }

        let bloom = self.bloom.as_mut().ok_or(EngineError::BloomDestroyed)?;

        let hdr = self
            .hdr
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if window.input().is_key_pressed(Key::F1) {
            bloom.toggle();

            println!("Bloom: {}", bloom.is_enabled());
        }

        if window.input().is_key_pressed(Key::F2) {
            hdr.next_tone_mapping();

            println!("Tone Mapping: {}", hdr.tone_mapping().name(),);
        }

        if window.input().is_key_pressed(Key::F3) {
            let factor = match bloom.downsample_factor() {
                1 => 2,
                2 => 4,
                4 => 8,
                _ => 1,
            };

            bloom.set_downsample_factor(factor)?;

            println!("Downsample Factor: {factor}");
        }

        if window.input().is_key_pressed(Key::Up) {
            let intensity = (bloom.intensity() + 0.05).min(2.0);

            bloom.set_intensity(intensity)?;

            println!("Bloom Intensity: {intensity:.2}");
        }

        if window.input().is_key_pressed(Key::Down) {
            let intensity = (bloom.intensity() - 0.05).max(0.0);

            bloom.set_intensity(intensity)?;

            println!("Bloom Intensity: {intensity:.2}");
        }

        if window.input().is_key_pressed(Key::Right) {
            let threshold = (bloom.threshold() + 0.25).min(20.0);

            bloom.set_threshold(threshold)?;

            println!("Bloom Threshold: {threshold:.2}");
        }

        if window.input().is_key_pressed(Key::Left) {
            let threshold = (bloom.threshold() - 0.25).max(0.0);

            bloom.set_threshold(threshold)?;

            println!("Bloom Threshold: {threshold:.2}");
        }

        if window.input().is_key_pressed(Key::PageUp) {
            let iterations = (bloom.iterations() + 1).min(BloomConfig::MAX_ITERATIONS);

            bloom.set_iterations(iterations)?;

            println!("Blur Iterations: {iterations}");
        }

        if window.input().is_key_pressed(Key::PageDown) {
            let iterations = bloom.iterations().saturating_sub(1).max(1);

            bloom.set_iterations(iterations)?;

            println!("Blur Iterations: {iterations}");
        }

        if window.input().is_key_pressed(Key::R) {
            bloom.set_config(BloomConfig::default())?;
            hdr.set_config(Default::default())?;

            println!("Bloom and HDR configuration reset");
        }

        Ok(())
    }
}

impl WindowHandler for BloomExample {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        let (width, height) = ctx.framebuffer_size();

        let width = width.max(1) as u32;
        let height = height.max(1) as u32;

        self.hdr = Some(HdrPipeline::new(&mut ctx, width, height)?);

        self.bloom = Some(Bloom::new(&mut ctx, width, height)?);

        self.triangle = Some(FullscreenTriangle::new(&mut ctx)?);

        self.shader = Some(ctx.create_shader(VERTEX_SOURCE, FRAGMENT_SOURCE)?);

        println!("F1: Toggle Bloom");
        println!("F2: Next Tone Mapping");
        println!("F3: Downsample Factor");
        println!("Up/Down: Bloom Intensity");
        println!("Left/Right: Bloom Threshold");
        println!("Page Up/Down: Blur Iterations");
        println!("Space: Pause Animation");
        println!("R: Reset Configuration");
        println!("Escape: Exit");

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self.update_input(window)?;

        if !self.paused {
            self.elapsed += delta_time;
        }

        let hdr = self
            .hdr
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let bloom = self.bloom.as_mut().ok_or(EngineError::BloomDestroyed)?;

        let triangle = self
            .triangle
            .as_ref()
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;

        let elapsed = self.elapsed;

        let mut ctx = window.render_context();

        hdr.render_with_bloom(&mut ctx, bloom, |ctx| {
            let aspect = ctx.viewport_aspect_ratio();

            ctx.set_uniform_float(shader, "uAspect", aspect)?;

            ctx.set_uniform_float(shader, "uTime", elapsed)?;

            triangle.draw(ctx, shader)
        })
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();

        if let Some(mut bloom) = self.bloom.take()
            && let Err(error) = bloom.destroy(&mut ctx)
        {
            eprintln!("{error}");
        }

        if let Some(mut hdr) = self.hdr.take()
            && let Err(error) = hdr.destroy(&mut ctx)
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
            title: "Iron Engine - Bloom".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        BloomExample::new(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
