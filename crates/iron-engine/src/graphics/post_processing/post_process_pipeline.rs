use crate::{
    EngineError, EngineResult, RenderContext, RenderTarget, RenderTargetConfig, TextureFormat,
    TextureId,
};

use super::{FullscreenTriangle, PingPongTargets, PostProcessEffect, PostProcessPass};

#[derive(Debug)]
pub struct PostProcessPipeline {
    scene_target: RenderTarget,
    targets: PingPongTargets,
    triangle: FullscreenTriangle,
    presentation: PostProcessPass,
    passes: Vec<PostProcessPass>,
    enabled: bool,
}

impl PostProcessPipeline {
    pub fn new(ctx: &mut RenderContext<'_>, width: u32, height: u32) -> EngineResult<Self> {
        Self::with_config(ctx, RenderTargetConfig::new(width, height))
    }

    pub fn with_config(
        ctx: &mut RenderContext<'_>,
        config: RenderTargetConfig,
    ) -> EngineResult<Self> {
        if !config.is_valid() || !config.color_format.is_color() {
            return Err(EngineError::InvalidPostProcessPipelineConfig);
        }

        let mut scene_target = RenderTarget::new(ctx, config)?;

        let mut targets =
            match PingPongTargets::new(ctx, config.width, config.height, config.color_format) {
                Ok(targets) => targets,

                Err(error) => {
                    let _ = scene_target.destroy(ctx);

                    return Err(error);
                }
            };

        let mut triangle = match FullscreenTriangle::new(ctx) {
            Ok(triangle) => triangle,

            Err(error) => {
                let _ = targets.destroy(ctx);
                let _ = scene_target.destroy(ctx);

                return Err(error);
            }
        };

        let presentation = match PostProcessPass::copy(ctx) {
            Ok(pass) => pass,

            Err(error) => {
                let _ = triangle.destroy(ctx);
                let _ = targets.destroy(ctx);
                let _ = scene_target.destroy(ctx);

                return Err(error);
            }
        };

        Ok(Self {
            scene_target,
            targets,
            triangle,
            presentation,
            passes: Vec::new(),
            enabled: true,
        })
    }

    pub fn config(&self) -> RenderTargetConfig {
        self.scene_target.config()
    }

    pub fn width(&self) -> u32 {
        self.scene_target.width()
    }

    pub fn height(&self) -> u32 {
        self.scene_target.height()
    }

    pub fn size(&self) -> (u32, u32) {
        self.scene_target.size()
    }

    pub fn format(&self) -> TextureFormat {
        self.config().color_format
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.scene_target.aspect_ratio()
    }

    pub fn scene_target(&self) -> &RenderTarget {
        &self.scene_target
    }

    pub fn scene_texture(&self) -> EngineResult<TextureId> {
        self.scene_target.color_texture()
    }

    pub fn presentation(&self) -> &PostProcessPass {
        &self.presentation
    }

    pub fn replace_presentation(&mut self, pass: PostProcessPass) -> PostProcessPass {
        std::mem::replace(&mut self.presentation, pass)
    }

    pub fn is_valid(&self) -> bool {
        self.scene_target.is_valid()
            && self.targets.is_valid()
            && self.triangle.is_valid()
            && self.presentation.is_valid()
    }

    pub fn is_destroyed(&self) -> bool {
        self.scene_target.is_destroyed()
            && self.targets.is_destroyed()
            && self.triangle.is_destroyed()
            && self.presentation.is_destroyed()
            && self.passes.iter().all(PostProcessPass::is_destroyed)
    }

    fn validate(&self) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::PostProcessPipelineDestroyed);
        }

        Ok(())
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn passes(&self) -> &[PostProcessPass] {
        &self.passes
    }

    pub fn pass_count(&self) -> usize {
        self.passes.len()
    }

    pub fn enabled_pass_count(&self) -> usize {
        self.passes.iter().filter(|pass| pass.is_enabled()).count()
    }

    pub fn pass(&self, index: usize) -> EngineResult<&PostProcessPass> {
        self.passes
            .get(index)
            .ok_or(EngineError::InvalidPostProcessPassIndex { index })
    }

    pub fn pass_mut(&mut self, index: usize) -> EngineResult<&mut PostProcessPass> {
        self.passes
            .get_mut(index)
            .ok_or(EngineError::InvalidPostProcessPassIndex { index })
    }

    pub fn add_pass(&mut self, pass: PostProcessPass) -> usize {
        let index = self.passes.len();

        self.passes.push(pass);

        index
    }

    pub fn add_effect(
        &mut self,
        ctx: &mut RenderContext<'_>,
        effect: PostProcessEffect,
    ) -> EngineResult<usize> {
        self.validate()?;

        let pass = effect.create_pass(ctx)?;

        Ok(self.add_pass(pass))
    }

    pub fn remove_pass(&mut self, index: usize) -> EngineResult<PostProcessPass> {
        self.pass(index)?;

        Ok(self.passes.remove(index))
    }

    pub fn swap_passes(&mut self, first: usize, second: usize) -> EngineResult<()> {
        self.pass(first)?;
        self.pass(second)?;

        self.passes.swap(first, second);

        Ok(())
    }

    pub fn set_pass_enabled(&mut self, index: usize, enabled: bool) -> EngineResult<()> {
        self.pass_mut(index)?.set_enabled(enabled);

        Ok(())
    }

    pub fn toggle_pass(&mut self, index: usize) -> EngineResult<()> {
        self.pass_mut(index)?.toggle();

        Ok(())
    }

    pub fn clear_passes(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let mut result = Ok(());

        for pass in &mut self.passes {
            result = result.and(pass.destroy(ctx));
        }

        self.passes.retain(|pass| !pass.is_destroyed());

        result
    }

    pub fn resize(
        &mut self,
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
    ) -> EngineResult<()> {
        self.validate()?;

        if self.size() == (width, height) {
            return Ok(());
        }

        let mut scene_target = self.scene_target.resized(ctx, width, height)?;

        let targets = match self.targets.resized(ctx, width, height) {
            Ok(targets) => targets,

            Err(error) => {
                let _ = scene_target.destroy(ctx);

                return Err(error);
            }
        };

        let mut old_scene_target = std::mem::replace(&mut self.scene_target, scene_target);

        let mut old_targets = std::mem::replace(&mut self.targets, targets);

        let scene_result = old_scene_target.destroy(ctx);
        let targets_result = old_targets.destroy(ctx);

        scene_result.and(targets_result)
    }

    pub fn process(
        &mut self,
        ctx: &mut RenderContext<'_>,
        input: TextureId,
    ) -> EngineResult<TextureId> {
        self.validate()?;

        ctx.texture_format(input)?;

        if !self.enabled {
            return Ok(input);
        }

        self.targets.reset();

        let mut output = input;

        for pass in &self.passes {
            if !pass.is_enabled() {
                continue;
            }

            output = self
                .targets
                .execute_from(ctx, &self.triangle, pass, output)?;
        }

        Ok(output)
    }

    pub fn present(&self, ctx: &mut RenderContext<'_>, input: TextureId) -> EngineResult<()> {
        self.validate()?;

        self.presentation
            .execute_to_screen(ctx, &self.triangle, input)
    }

    pub fn render<F>(&mut self, ctx: &mut RenderContext<'_>, render: F) -> EngineResult<()>
    where
        F: FnOnce(&mut RenderContext<'_>) -> EngineResult<()>,
    {
        self.validate()?;

        let (width, height) = ctx.framebuffer_size();

        if width <= 0 || height <= 0 {
            return Ok(());
        }

        self.resize(ctx, width as u32, height as u32)?;

        self.scene_target.render(ctx, |ctx| {
            ctx.clear();

            render(ctx)
        })?;

        let input = self.scene_texture()?;
        let output = self.process(ctx, input)?;

        self.present(ctx, output)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        self.enabled = false;

        let passes = self.clear_passes(ctx);
        let presentation = self.presentation.destroy(ctx);
        let triangle = self.triangle.destroy(ctx);
        let targets = self.targets.destroy(ctx);
        let scene_target = self.scene_target.destroy(ctx);

        passes
            .and(presentation)
            .and(triangle)
            .and(targets)
            .and(scene_target)
    }
}
