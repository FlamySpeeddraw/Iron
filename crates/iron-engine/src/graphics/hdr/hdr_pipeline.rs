use crate::{
    EngineError, EngineResult, PostProcessPass, PostProcessPipeline, RenderContext,
    RenderTargetConfig, TextureFormat, TextureId,
};

use super::{HdrConfig, ToneMapping};

#[derive(Debug)]
pub struct HdrPipeline {
    pipeline: PostProcessPipeline,
    config: HdrConfig,
}

impl HdrPipeline {
    const PRESENTATION_SOURCE: &str =
        include_str!("../../../assets/shaders/hdr/tone_mapping.frag.glsl");

    pub fn new(ctx: &mut RenderContext<'_>, width: u32, height: u32) -> EngineResult<Self> {
        Self::with_config(ctx, width, height, HdrConfig::default())
    }

    pub fn with_config(
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
        config: HdrConfig,
    ) -> EngineResult<Self> {
        if !config.is_valid() {
            return Err(EngineError::InvalidHdrConfig);
        }

        let target_config =
            RenderTargetConfig::new(width, height).with_color_format(TextureFormat::Rgba16F);

        let mut pipeline = PostProcessPipeline::with_config(ctx, target_config)?;

        let presentation = match PostProcessPass::new(ctx, Self::PRESENTATION_SOURCE) {
            Ok(pass) => pass,

            Err(error) => {
                let _ = pipeline.destroy(ctx);
                return Err(error);
            }
        };

        let mut previous = pipeline.replace_presentation(presentation);

        if let Err(error) = previous.destroy(ctx) {
            let _ = pipeline.destroy(ctx);
            return Err(error);
        }

        let hdr = Self { pipeline, config };

        Ok(hdr)
    }

    pub fn config(&self) -> HdrConfig {
        self.config
    }

    pub fn set_config(&mut self, config: HdrConfig) -> EngineResult<()> {
        if !config.is_valid() {
            return Err(EngineError::InvalidHdrConfig);
        }

        self.config = config;

        Ok(())
    }

    pub fn exposure(&self) -> f32 {
        self.config.exposure
    }

    pub fn set_exposure(&mut self, exposure: f32) -> EngineResult<()> {
        self.set_config(self.config.with_exposure(exposure))
    }

    pub fn gamma(&self) -> f32 {
        self.config.gamma
    }

    pub fn set_gamma(&mut self, gamma: f32) -> EngineResult<()> {
        self.set_config(self.config.with_gamma(gamma))
    }

    pub fn tone_mapping(&self) -> ToneMapping {
        self.config.tone_mapping
    }

    pub fn set_tone_mapping(&mut self, tone_mapping: ToneMapping) {
        self.config.tone_mapping = tone_mapping;
    }

    pub fn next_tone_mapping(&mut self) {
        self.config.tone_mapping = self.config.tone_mapping.next();
    }

    pub fn tone_mapping_enabled(&self) -> bool {
        self.config.tone_mapping_enabled
    }

    pub fn set_tone_mapping_enabled(&mut self, enabled: bool) {
        self.config.tone_mapping_enabled = enabled;
    }

    pub fn gamma_correction_enabled(&self) -> bool {
        self.config.gamma_correction
    }

    pub fn set_gamma_correction_enabled(&mut self, enabled: bool) {
        self.config.gamma_correction = enabled;
    }

    pub fn pipeline(&self) -> &PostProcessPipeline {
        &self.pipeline
    }

    pub fn pipeline_mut(&mut self) -> &mut PostProcessPipeline {
        &mut self.pipeline
    }

    pub fn size(&self) -> (u32, u32) {
        self.pipeline.size()
    }

    pub fn width(&self) -> u32 {
        self.pipeline.width()
    }

    pub fn height(&self) -> u32 {
        self.pipeline.height()
    }

    pub fn format(&self) -> TextureFormat {
        self.pipeline.format()
    }

    pub fn is_valid(&self) -> bool {
        self.pipeline.is_valid()
    }

    pub fn is_destroyed(&self) -> bool {
        self.pipeline.is_destroyed()
    }

    pub fn scene_texture(&self) -> EngineResult<TextureId> {
        self.pipeline.scene_texture()
    }

    pub fn resize(
        &mut self,
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
    ) -> EngineResult<()> {
        self.pipeline.resize(ctx, width, height)
    }

    fn apply_config(&self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let shader = self.pipeline.presentation().shader()?;

        ctx.set_uniform_float(shader, "uExposure", self.config.exposure)?;

        ctx.set_uniform_float(shader, "uGamma", self.config.gamma)?;

        ctx.set_uniform_int(
            shader,
            "uToneMapping",
            self.config.effective_tone_mapping().shader_value(),
        )?;

        ctx.set_uniform_bool(shader, "uGammaCorrection", self.config.gamma_correction)
    }

    pub fn process(
        &mut self,
        ctx: &mut RenderContext<'_>,
        input: TextureId,
    ) -> EngineResult<TextureId> {
        ctx.profile_render_pass("hdr.process", |ctx| self.pipeline.process(ctx, input))
    }

    pub fn present(&self, ctx: &mut RenderContext<'_>, input: TextureId) -> EngineResult<()> {
        self.apply_config(ctx)?;

        ctx.profile_render_pass("hdr.present", |ctx| self.pipeline.present(ctx, input))
    }

    pub fn render<F>(&mut self, ctx: &mut RenderContext<'_>, render: F) -> EngineResult<()>
    where
        F: FnOnce(&mut RenderContext<'_>) -> EngineResult<()>,
    {
        self.apply_config(ctx)?;

        ctx.profile_render_pass("hdr.render", |ctx| self.pipeline.render(ctx, render))
    }

    pub fn render_with_bloom<F>(
        &mut self,
        ctx: &mut RenderContext<'_>,
        bloom: &mut crate::Bloom,
        render: F,
    ) -> EngineResult<()>
    where
        F: FnOnce(&mut RenderContext<'_>) -> EngineResult<()>,
    {
        let (width, height) = ctx.framebuffer_size();

        if width <= 0 || height <= 0 {
            return Ok(());
        }

        self.pipeline.resize(ctx, width as u32, height as u32)?;

        ctx.profile_render_pass("hdr.scene", |ctx| {
            self.pipeline.scene_target().render(ctx, |ctx| {
                ctx.clear();

                render(ctx)
            })
        })?;

        let input = self.pipeline.scene_texture()?;

        let output = bloom.apply(ctx, input)?;

        let output =
            ctx.profile_render_pass("hdr.process", |ctx| self.pipeline.process(ctx, output))?;

        self.present(ctx, output)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        self.pipeline.destroy(ctx)
    }
}
