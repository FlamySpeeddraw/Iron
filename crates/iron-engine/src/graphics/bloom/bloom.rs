use crate::{
    EngineError, EngineResult, FullscreenTriangle, PingPongTargets, PostProcessPass, RenderContext,
    RenderTarget, RenderTargetConfig, TextureFormat, TextureId,
};

use super::BloomConfig;

#[derive(Debug)]
pub struct Bloom {
    config: BloomConfig,
    targets: PingPongTargets,
    composite_target: RenderTarget,
    triangle: FullscreenTriangle,
    extraction: PostProcessPass,
    blur: PostProcessPass,
    composite: PostProcessPass,
}

impl Bloom {
    const EXTRACTION_SOURCE: &str =
        include_str!("../../../assets/shaders/bloom/bright_extract.frag.glsl");

    const BLUR_SOURCE: &str = include_str!("../../../assets/shaders/bloom/gaussian_blur.frag.glsl");

    const COMPOSITE_SOURCE: &str =
        include_str!("../../../assets/shaders/bloom/composite.frag.glsl");

    const BLOOM_TEXTURE_UNIT: u32 = 1;

    pub fn new(ctx: &mut RenderContext<'_>, width: u32, height: u32) -> EngineResult<Self> {
        Self::with_config(ctx, width, height, BloomConfig::default())
    }

    pub fn with_config(
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
        config: BloomConfig,
    ) -> EngineResult<Self> {
        if !config.is_valid() || width == 0 || height == 0 {
            return Err(EngineError::InvalidBloomConfig);
        }

        let (blur_width, blur_height) = config.downsampled_size(width, height);

        let mut targets =
            PingPongTargets::new(ctx, blur_width, blur_height, TextureFormat::Rgba16F)?;

        let composite_config =
            RenderTargetConfig::color_only(width, height).with_color_format(TextureFormat::Rgba16F);

        let mut composite_target = match RenderTarget::new(ctx, composite_config) {
            Ok(target) => target,

            Err(error) => {
                let _ = targets.destroy(ctx);
                return Err(error);
            }
        };

        let mut triangle = match FullscreenTriangle::new(ctx) {
            Ok(triangle) => triangle,

            Err(error) => {
                let _ = composite_target.destroy(ctx);
                let _ = targets.destroy(ctx);
                return Err(error);
            }
        };

        let mut extraction = match PostProcessPass::new(ctx, Self::EXTRACTION_SOURCE) {
            Ok(pass) => pass,

            Err(error) => {
                let _ = triangle.destroy(ctx);
                let _ = composite_target.destroy(ctx);
                let _ = targets.destroy(ctx);
                return Err(error);
            }
        };

        let mut blur = match PostProcessPass::new(ctx, Self::BLUR_SOURCE) {
            Ok(pass) => pass,

            Err(error) => {
                let _ = extraction.destroy(ctx);
                let _ = triangle.destroy(ctx);
                let _ = composite_target.destroy(ctx);
                let _ = targets.destroy(ctx);
                return Err(error);
            }
        };

        let composite = match PostProcessPass::new(ctx, Self::COMPOSITE_SOURCE) {
            Ok(pass) => pass,

            Err(error) => {
                let _ = blur.destroy(ctx);
                let _ = extraction.destroy(ctx);
                let _ = triangle.destroy(ctx);
                let _ = composite_target.destroy(ctx);
                let _ = targets.destroy(ctx);
                return Err(error);
            }
        };

        Ok(Self {
            config,
            targets,
            composite_target,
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
        self.config.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.config.enabled = enabled;
    }

    pub fn toggle(&mut self) {
        self.config.enabled = !self.config.enabled;
    }

    pub fn threshold(&self) -> f32 {
        self.config.threshold
    }

    pub fn set_threshold(&mut self, threshold: f32) -> EngineResult<()> {
        self.set_config(self.config.with_threshold(threshold))
    }

    pub fn soft_knee(&self) -> f32 {
        self.config.soft_knee
    }

    pub fn set_soft_knee(&mut self, soft_knee: f32) -> EngineResult<()> {
        self.set_config(self.config.with_soft_knee(soft_knee))
    }

    pub fn intensity(&self) -> f32 {
        self.config.intensity
    }

    pub fn set_intensity(&mut self, intensity: f32) -> EngineResult<()> {
        self.set_config(self.config.with_intensity(intensity))
    }

    pub fn radius(&self) -> f32 {
        self.config.radius
    }

    pub fn set_radius(&mut self, radius: f32) -> EngineResult<()> {
        self.set_config(self.config.with_radius(radius))
    }

    pub fn iterations(&self) -> u32 {
        self.config.iterations
    }

    pub fn set_iterations(&mut self, iterations: u32) -> EngineResult<()> {
        self.set_config(self.config.with_iterations(iterations))
    }

    pub fn downsample_factor(&self) -> u32 {
        self.config.downsample_factor
    }

    pub fn set_downsample_factor(&mut self, factor: u32) -> EngineResult<()> {
        self.set_config(self.config.with_downsample_factor(factor))
    }

    pub fn size(&self) -> (u32, u32) {
        self.composite_target.size()
    }

    pub fn blur_size(&self) -> (u32, u32) {
        self.targets.size()
    }

    pub fn is_valid(&self) -> bool {
        self.targets.is_valid()
            && self.composite_target.is_valid()
            && self.triangle.is_valid()
            && self.extraction.is_valid()
            && self.blur.is_valid()
            && self.composite.is_valid()
    }

    pub fn is_destroyed(&self) -> bool {
        self.targets.is_destroyed()
            && self.composite_target.is_destroyed()
            && self.triangle.is_destroyed()
            && self.extraction.is_destroyed()
            && self.blur.is_destroyed()
            && self.composite.is_destroyed()
    }

    fn validate(&self) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::BloomDestroyed);
        }

        Ok(())
    }

    pub fn resize(
        &mut self,
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
    ) -> EngineResult<()> {
        self.validate()?;

        if width == 0 || height == 0 {
            return Err(EngineError::InvalidBloomConfig);
        }

        let blur_size = self.config.downsampled_size(width, height);

        if self.size() == (width, height) && self.blur_size() == blur_size {
            return Ok(());
        }

        let mut composite_target = self.composite_target.resized(ctx, width, height)?;

        let targets = match self.targets.resized(ctx, blur_size.0, blur_size.1) {
            Ok(targets) => targets,

            Err(error) => {
                let _ = composite_target.destroy(ctx);
                return Err(error);
            }
        };

        let mut old_composite = std::mem::replace(&mut self.composite_target, composite_target);

        let mut old_targets = std::mem::replace(&mut self.targets, targets);

        let composite_result = old_composite.destroy(ctx);
        let targets_result = old_targets.destroy(ctx);

        composite_result.and(targets_result)
    }

    fn extract(&mut self, ctx: &mut RenderContext<'_>, input: TextureId) -> EngineResult<()> {
        let shader = self.extraction.shader()?;

        ctx.set_uniform_float(shader, "uThreshold", self.config.threshold)?;

        ctx.set_uniform_float(shader, "uSoftKnee", self.config.soft_knee)?;

        ctx.set_uniform_float(
            shader,
            "uDownsampleFactor",
            self.config.downsample_factor as f32,
        )?;

        self.targets.reset();

        self.targets
            .execute_from(ctx, &self.triangle, &self.extraction, input)?;

        Ok(())
    }

    fn blur_brightness(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let shader = self.blur.shader()?;

        ctx.set_uniform_float(shader, "uRadius", self.config.radius)?;

        for _ in 0..self.config.iterations {
            ctx.set_uniform_bool(shader, "uHorizontal", true)?;

            self.targets.execute(ctx, &self.triangle, &self.blur)?;

            ctx.set_uniform_bool(shader, "uHorizontal", false)?;

            self.targets.execute(ctx, &self.triangle, &self.blur)?;
        }

        Ok(())
    }

    fn compose(&self, ctx: &mut RenderContext<'_>, input: TextureId) -> EngineResult<TextureId> {
        let shader = self.composite.shader()?;
        let bloom = self.targets.read_texture()?;

        ctx.set_uniform_int(shader, "uBloomTexture", Self::BLOOM_TEXTURE_UNIT as i32)?;

        ctx.set_uniform_float(shader, "uBloomIntensity", self.config.intensity)?;

        let result = (|| {
            ctx.unbind_sampler(Self::BLOOM_TEXTURE_UNIT)?;

            ctx.bind_texture(bloom, Self::BLOOM_TEXTURE_UNIT)?;

            self.composite
                .execute_to_target(ctx, &self.triangle, input, &self.composite_target)
        })();

        let cleanup = ctx.unbind_texture(Self::BLOOM_TEXTURE_UNIT);

        result.and(cleanup)?;

        self.composite_target.color_texture()
    }

    pub fn apply(
        &mut self,
        ctx: &mut RenderContext<'_>,
        input: TextureId,
    ) -> EngineResult<TextureId> {
        self.validate()?;

        if !ctx.texture_format(input)?.is_hdr() {
            return Err(EngineError::InvalidBloomInput);
        }

        if !self.config.enabled || self.config.intensity == 0.0 {
            return Ok(input);
        }

        if self.targets.contains_texture(input) || self.composite_target.color_texture()? == input {
            return Err(EngineError::InvalidBloomInput);
        }

        let (width, height) = ctx.texture_size(input)?;

        self.resize(ctx, width, height)?;

        ctx.profile_render_pass("bloom.extract", |ctx| self.extract(ctx, input))?;
        ctx.profile_render_pass("bloom.blur", |ctx| self.blur_brightness(ctx))?;
        ctx.profile_render_pass("bloom.compose", |ctx| self.compose(ctx, input))
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        self.config.enabled = false;

        let composite = self.composite.destroy(ctx);
        let blur = self.blur.destroy(ctx);
        let extraction = self.extraction.destroy(ctx);
        let triangle = self.triangle.destroy(ctx);
        let composite_target = self.composite_target.destroy(ctx);
        let targets = self.targets.destroy(ctx);

        composite
            .and(blur)
            .and(extraction)
            .and(triangle)
            .and(composite_target)
            .and(targets)
    }
}
