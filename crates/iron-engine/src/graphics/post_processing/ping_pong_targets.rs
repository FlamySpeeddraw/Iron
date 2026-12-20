use crate::{
    EngineError, EngineResult, RenderContext, RenderTarget, RenderTargetConfig, TextureFormat,
    TextureId,
};

use super::{FullscreenTriangle, PostProcessPass};

#[derive(Debug)]
pub struct PingPongTargets {
    targets: [RenderTarget; 2],
    read_index: usize,
}

impl PingPongTargets {
    pub fn new(
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
        format: TextureFormat,
    ) -> EngineResult<Self> {
        let config = RenderTargetConfig::color_only(width, height).with_color_format(format);

        Self::with_config(ctx, config)
    }

    pub fn with_config(
        ctx: &mut RenderContext<'_>,
        config: RenderTargetConfig,
    ) -> EngineResult<Self> {
        if !config.is_valid() || config.has_depth() || !config.color_format.is_color() {
            return Err(EngineError::InvalidPingPongTargetsConfig);
        }

        let mut first = RenderTarget::new(ctx, config)?;

        let second = match RenderTarget::new(ctx, config) {
            Ok(target) => target,

            Err(error) => {
                let _ = first.destroy(ctx);

                return Err(error);
            }
        };

        Ok(Self {
            targets: [first, second],
            read_index: 0,
        })
    }

    pub fn config(&self) -> RenderTargetConfig {
        self.targets[0].config()
    }

    pub fn width(&self) -> u32 {
        self.config().width
    }

    pub fn height(&self) -> u32 {
        self.config().height
    }

    pub fn size(&self) -> (u32, u32) {
        self.config().size()
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.config().aspect_ratio()
    }

    pub fn format(&self) -> TextureFormat {
        self.config().color_format
    }

    pub fn is_valid(&self) -> bool {
        self.targets.iter().all(RenderTarget::is_valid)
    }

    pub fn is_destroyed(&self) -> bool {
        self.targets.iter().all(RenderTarget::is_destroyed)
    }

    fn validate(&self) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::PingPongTargetsDestroyed);
        }

        Ok(())
    }

    pub fn read_index(&self) -> usize {
        self.read_index
    }

    pub fn write_index(&self) -> usize {
        1 - self.read_index
    }

    pub fn read_target(&self) -> EngineResult<&RenderTarget> {
        self.validate()?;

        Ok(&self.targets[self.read_index()])
    }

    pub fn write_target(&self) -> EngineResult<&RenderTarget> {
        self.validate()?;

        Ok(&self.targets[self.write_index()])
    }

    pub fn read_texture(&self) -> EngineResult<TextureId> {
        self.read_target()?.color_texture()
    }

    pub fn write_texture(&self) -> EngineResult<TextureId> {
        self.write_target()?.color_texture()
    }

    pub fn contains_texture(&self, texture: TextureId) -> bool {
        self.targets
            .iter()
            .any(|target| target.color_texture().ok() == Some(texture))
    }

    pub fn swap(&mut self) {
        self.read_index = self.write_index();
    }

    pub fn reset(&mut self) {
        self.read_index = 0;
    }

    pub fn execute_from(
        &mut self,
        ctx: &mut RenderContext<'_>,
        triangle: &FullscreenTriangle,
        pass: &PostProcessPass,
        input: TextureId,
    ) -> EngineResult<TextureId> {
        self.validate()?;

        let write_index = if input == self.write_texture()? {
            self.read_index()
        } else {
            self.write_index()
        };

        let target = &self.targets[write_index];

        pass.execute_to_target(ctx, triangle, input, target)?;

        self.read_index = write_index;

        self.read_texture()
    }

    pub fn execute(
        &mut self,
        ctx: &mut RenderContext<'_>,
        triangle: &FullscreenTriangle,
        pass: &PostProcessPass,
    ) -> EngineResult<TextureId> {
        let input = self.read_texture()?;

        self.execute_from(ctx, triangle, pass, input)
    }

    pub fn resized(
        &self,
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
    ) -> EngineResult<Self> {
        self.validate()?;

        Self::with_config(ctx, self.config().with_size(width, height))
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let first = self.targets[0].destroy(ctx);
        let second = self.targets[1].destroy(ctx);

        self.reset();

        first.and(second)
    }
}
