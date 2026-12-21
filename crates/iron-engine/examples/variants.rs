use engine::{
    Engine, EngineError, EngineResult, FullscreenTriangle, Key, ShaderId, ShaderPermutations,
    Window, WindowConfig, WindowHandler,
};
use std::path::Path;

#[path = "variants/verification.rs"]
mod verification;

#[derive(Default)]
struct Variants {
    triangle: Option<FullscreenTriangle>,
    shaders: Vec<ShaderId>,
    time: f32,
    frames: u32,
    verify: bool,
}

impl WindowHandler for Variants {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/shaders");
        let vertex = root.join("post_processing/fullscreen.vert.glsl");
        let fragment = root.join("variants/sphere.frag.glsl");
        let mut permutations = ShaderPermutations::default();
        permutations
            .add_axis("BANDS", [0, 1])?
            .add_axis("WARM", [0, 1])?;
        self.triangle = Some(FullscreenTriangle::new(&mut ctx)?);
        for variant in permutations.variants() {
            let id = ctx.load_shader_variant_asset(&vertex, &fragment, &variant)?;
            assert!(!self.shaders.contains(&id));
            self.shaders.push(id);
            ctx.set_shader_hot_reload(id, true)?;
            if self.verify {
                let shared = ctx.load_shader_variant_asset(&vertex, &fragment, &variant)?;
                assert_eq!(shared, id);
                assert_eq!(ctx.shader_asset_references(id)?, 2);
                ctx.release_shader_asset(shared)?;
                let before = ctx.shader_cache_statistics();
                let separate =
                    ctx.create_shader_variant_from_files(&vertex, &fragment, &variant)?;
                assert_ne!(separate, id);
                ctx.delete_shader(separate)?;
                ctx.reload_shader(id)?;
                assert_eq!(ctx.shader_cache_statistics().hits, before.hits + 4);
            }
        }
        if self.verify {
            verification::verify_reload(&mut ctx, &vertex)?;
            verification::verify_cache(&mut ctx)?;
        }
        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, dt: f32) -> EngineResult<()> {
        if window.input().is_key_pressed(Key::Escape) || (self.verify && self.frames == 60) {
            window.close();
            return Ok(());
        }
        self.time += dt;
        let mut ctx = window.render_context();
        let (w, h) = ctx.framebuffer_size();
        if w < 2 || h < 2 {
            return Ok(());
        }
        let triangle = self
            .triangle
            .as_ref()
            .ok_or(EngineError::InvalidGraphicsResource)?;
        for (i, &id) in self.shaders.iter().enumerate() {
            let x = (i % 2) as i32;
            let y = (i / 2) as i32;
            let width = (x + 1) * w / 2 - x * w / 2;
            let height = (y + 1) * h / 2 - y * h / 2;
            ctx.set_viewport(x * w / 2, y * h / 2, width, height)?;
            ctx.set_uniform_float(id, "time", self.time)?;
            ctx.set_uniform_float(id, "aspect", width as f32 / height as f32)?;
            triangle.draw(&mut ctx, id)?;
        }
        ctx.reset_viewport()?;
        self.frames += 1;
        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();
        for id in self.shaders.drain(..) {
            if let Err(error) = ctx.release_shader_asset(id) {
                eprintln!("{error}");
            }
        }
        if let Some(mut triangle) = self.triangle.take()
            && let Err(error) = triangle.destroy(&mut ctx)
        {
            eprintln!("{error}");
        }
        if self.verify {
            assert_eq!(ctx.resource_statistics().live_resources, 0);
            println!("Rendered {} frames with four variants", self.frames);
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Shader variants".into(),
            ..Default::default()
        },
        Variants {
            verify: std::env::args().any(|arg| arg == "--verify"),
            ..Default::default()
        },
    )?;
    engine.run(|_| {})
}
