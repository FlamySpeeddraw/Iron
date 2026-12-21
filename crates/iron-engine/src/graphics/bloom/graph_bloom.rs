use crate::{
    BloomConfig, EngineError, EngineResult, FullscreenTriangle, PostProcessPass, RenderContext,
    RenderTarget, TextureId,
};

#[derive(Debug)]
pub struct GraphBloom {
    config: BloomConfig,
    triangle: FullscreenTriangle,
    extraction: PostProcessPass,
    blur: PostProcessPass,
    composite: PostProcessPass,
}

impl GraphBloom {
    const EXTRACTION_SOURCE: &str =
        include_str!("../../../assets/shaders/bloom/bright_extract.frag.glsl");

    const BLUR_SOURCE: &str = include_str!("../../../assets/shaders/bloom/gaussian_blur.frag.glsl");

    const COMPOSITE_SOURCE: &str =
        include_str!("../../../assets/shaders/bloom/composite.frag.glsl");

    pub fn new(ctx: &mut RenderContext<'_>, config: BloomConfig) -> EngineResult<Self> {
        if !config.is_valid() {
            return Err(EngineError::InvalidBloomConfig);
        }

        let mut triangle = FullscreenTriangle::new(ctx)?;

        let mut extraction = match PostProcessPass::new(ctx, Self::EXTRACTION_SOURCE) {
            Ok(pass) => pass,
            Err(error) => {
                let _ = triangle.destroy(ctx);
                return Err(error);
            }
        };

        let mut blur = match PostProcessPass::new(ctx, Self::BLUR_SOURCE) {
            Ok(pass) => pass,
            Err(error) => {
                let _ = extraction.destroy(ctx);
                let _ = triangle.destroy(ctx);
                return Err(error);
            }
        };

        let composite = match PostProcessPass::new(ctx, Self::COMPOSITE_SOURCE) {
            Ok(pass) => pass,
            Err(error) => {
                let _ = blur.destroy(ctx);
                let _ = extraction.destroy(ctx);
                let _ = triangle.destroy(ctx);
                return Err(error);
            }
        };

        Ok(Self {
            config,
            triangle,
            extraction,
            blur,
            composite,
        })
    }

    pub fn config(&self) -> BloomConfig {
        self.config
    }

    pub fn set_config(&mut self, config: BloomConfig) -> EngineResult<()> {
        if !config.is_valid() {
            return Err(EngineError::InvalidBloomConfig);
        }

        self.config = config;

        Ok(())
    }

    pub fn is_enabled(&self) -> bool {
        self.config.enabled && self.config.intensity > 0.0
    }

    pub fn extract(
        &self,
        ctx: &mut RenderContext<'_>,
        input: TextureId,
        output: &RenderTarget,
    ) -> EngineResult<()> {
        let shader = self.extraction.shader()?;

        ctx.set_uniform_float(shader, "uThreshold", self.config.threshold)?;

        ctx.set_uniform_float(shader, "uSoftKnee", self.config.soft_knee)?;

        ctx.set_uniform_float(
            shader,
            "uDownsampleFactor",
            self.config.downsample_factor as f32,
        )?;

        self.extraction
            .execute_to_target(ctx, &self.triangle, input, output)
    }

    pub fn blur(
        &self,
        ctx: &mut RenderContext<'_>,
        input: TextureId,
        output: &RenderTarget,
        horizontal: bool,
    ) -> EngineResult<()> {
        let shader = self.blur.shader()?;

        ctx.set_uniform_float(shader, "uRadius", self.config.radius)?;

        ctx.set_uniform_bool(shader, "uHorizontal", horizontal)?;

        self.blur
            .execute_to_target(ctx, &self.triangle, input, output)
    }

    pub fn composite(
        &self,
        ctx: &mut RenderContext<'_>,
        scene: TextureId,
        bloom: TextureId,
        output: &RenderTarget,
    ) -> EngineResult<()> {
        let shader = self.composite.shader()?;

        ctx.set_uniform_int(shader, "uBloomTexture", 1)?;

        ctx.set_uniform_float(shader, "uBloomIntensity", self.config.intensity)?;

        let result = (|| {
            ctx.unbind_sampler(1)?;
            ctx.bind_texture(bloom, 1)?;

            self.composite
                .execute_to_target(ctx, &self.triangle, scene, output)
        })();

        let cleanup = ctx.unbind_texture(1);

        result.and(cleanup)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let composite = self.composite.destroy(ctx);
        let blur = self.blur.destroy(ctx);
        let extraction = self.extraction.destroy(ctx);
        let triangle = self.triangle.destroy(ctx);

        composite.and(blur).and(extraction).and(triangle)
    }
}
