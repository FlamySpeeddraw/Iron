use crate::{
    EngineError, EngineResult, FullscreenTriangle, HdrConfig, PostProcessPass, RenderContext,
    TextureId,
};

#[derive(Debug)]
pub struct GraphToneMapping {
    config: HdrConfig,
    triangle: FullscreenTriangle,
    presentation: PostProcessPass,
}

impl GraphToneMapping {
    const SOURCE: &str = include_str!("../../../assets/shaders/hdr/tone_mapping.frag.glsl");

    pub fn new(ctx: &mut RenderContext<'_>, config: HdrConfig) -> EngineResult<Self> {
        if !config.is_valid() {
            return Err(EngineError::InvalidHdrConfig);
        }

        let mut triangle = FullscreenTriangle::new(ctx)?;

        let presentation = match PostProcessPass::new(ctx, Self::SOURCE) {
            Ok(pass) => pass,
            Err(error) => {
                let _ = triangle.destroy(ctx);
                return Err(error);
            }
        };

        Ok(Self {
            config,
            triangle,
            presentation,
        })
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

    pub fn present(&self, ctx: &mut RenderContext<'_>, input: TextureId) -> EngineResult<()> {
        let shader = self.presentation.shader()?;

        ctx.set_uniform_float(shader, "uExposure", self.config.exposure)?;

        ctx.set_uniform_float(shader, "uGamma", self.config.gamma)?;

        ctx.set_uniform_int(
            shader,
            "uToneMapping",
            self.config.effective_tone_mapping().shader_value(),
        )?;

        ctx.set_uniform_bool(shader, "uGammaCorrection", self.config.gamma_correction)?;

        self.presentation.execute(ctx, &self.triangle, input)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let presentation = self.presentation.destroy(ctx);
        let triangle = self.triangle.destroy(ctx);

        presentation.and(triangle)
    }
}
