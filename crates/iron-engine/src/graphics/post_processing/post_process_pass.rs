use std::path::Path;

use crate::{
    BlendMode, CullMode, EngineError, EngineResult, PolygonMode, RenderContext, RenderState,
    RenderTarget, ShaderId, TextureId,
};

use super::FullscreenTriangle;

#[derive(Debug)]
pub struct PostProcessPass {
    shader: Option<ShaderId>,
    enabled: bool,
}

impl PostProcessPass {
    const VERTEX_SOURCE: &str =
        include_str!("../../../assets/shaders/post_processing/fullscreen.vert.glsl");

    const COPY_SOURCE: &str =
        include_str!("../../../assets/shaders/post_processing/copy.frag.glsl");

    pub const INPUT_TEXTURE_UNIT: u32 = 0;
    pub const INPUT_TEXTURE_UNIFORM: &str = "uInputTexture";

    pub fn new(ctx: &mut RenderContext<'_>, fragment_source: &str) -> EngineResult<Self> {
        let shader = ctx.create_shader(Self::VERTEX_SOURCE, fragment_source)?;

        match ctx.set_uniform_int(
            shader,
            Self::INPUT_TEXTURE_UNIFORM,
            Self::INPUT_TEXTURE_UNIT as i32,
        ) {
            Ok(()) => Ok(Self {
                shader: Some(shader),
                enabled: true,
            }),

            Err(error) => {
                let _ = ctx.delete_shader(shader);

                Err(error)
            }
        }
    }

    pub fn from_file(ctx: &mut RenderContext<'_>, path: impl AsRef<Path>) -> EngineResult<Self> {
        let path = path.as_ref();

        let source =
            std::fs::read_to_string(path).map_err(|source| EngineError::ShaderFileRead {
                path: path.to_path_buf(),
                source,
            })?;

        Self::new(ctx, &source)
    }

    pub fn copy(ctx: &mut RenderContext<'_>) -> EngineResult<Self> {
        Self::new(ctx, Self::COPY_SOURCE)
    }

    pub fn shader(&self) -> EngineResult<ShaderId> {
        self.shader.ok_or(EngineError::PostProcessPassDestroyed)
    }

    pub fn is_valid(&self) -> bool {
        self.shader.is_some()
    }

    pub fn is_destroyed(&self) -> bool {
        self.shader.is_none()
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

    fn validate_input(&self, ctx: &RenderContext<'_>, input: TextureId) -> EngineResult<()> {
        if !ctx.texture_format(input)?.is_color() {
            return Err(EngineError::InvalidPostProcessInput);
        }

        Ok(())
    }

    fn validate_destination(&self, ctx: &RenderContext<'_>, input: TextureId) -> EngineResult<()> {
        if let Some(framebuffer) = ctx.active_framebuffer() {
            let config = ctx.framebuffer_config(framebuffer)?;

            if config.color_attachments.contains(&input)
                || config.depth_texture_attachment == Some(input)
            {
                return Err(EngineError::PostProcessFeedbackLoop);
            }
        }

        Ok(())
    }

    fn render_state(previous: RenderState) -> RenderState {
        RenderState {
            polygon_mode: PolygonMode::Fill,
            cull_mode: CullMode::None,
            depth_test: false,
            depth_write: false,
            blend_mode: BlendMode::Disabled,
            ..previous
        }
    }

    pub fn execute(
        &self,
        ctx: &mut RenderContext<'_>,
        triangle: &FullscreenTriangle,
        input: TextureId,
    ) -> EngineResult<()> {
        let shader = self.shader()?;

        self.validate_input(ctx, input)?;
        self.validate_destination(ctx, input)?;

        triangle.mesh()?;

        let previous_state = ctx.render_state();
        let previous_scissor = ctx.scissor_rect();

        ctx.set_render_state(Self::render_state(previous_state));

        let result = (|| {
            ctx.disable_scissor()?;

            ctx.unbind_sampler(Self::INPUT_TEXTURE_UNIT)?;

            ctx.bind_texture(input, Self::INPUT_TEXTURE_UNIT)?;

            ctx.set_uniform_int(
                shader,
                Self::INPUT_TEXTURE_UNIFORM,
                Self::INPUT_TEXTURE_UNIT as i32,
            )?;

            triangle.draw(ctx, shader)
        })();

        let unbind = ctx.unbind_texture(Self::INPUT_TEXTURE_UNIT);
        let restore_scissor = ctx.restore_scissor(previous_scissor);

        ctx.set_render_state(previous_state);

        result.and(unbind).and(restore_scissor)
    }

    pub fn execute_to_target(
        &self,
        ctx: &mut RenderContext<'_>,
        triangle: &FullscreenTriangle,
        input: TextureId,
        target: &RenderTarget,
    ) -> EngineResult<()> {
        if input == target.color_texture()? {
            return Err(EngineError::PostProcessFeedbackLoop);
        }

        target.render(ctx, |ctx| self.execute(ctx, triangle, input))
    }

    pub fn execute_to_screen(
        &self,
        ctx: &mut RenderContext<'_>,
        triangle: &FullscreenTriangle,
        input: TextureId,
    ) -> EngineResult<()> {
        self.shader()?;
        self.validate_input(ctx, input)?;

        triangle.mesh()?;

        let previous_framebuffer = ctx.active_framebuffer();
        let previous_viewport = ctx.viewport();

        let result = (|| {
            ctx.unbind_framebuffer()?;
            ctx.reset_viewport()?;

            self.execute(ctx, triangle, input)
        })();

        let restore_framebuffer = match previous_framebuffer {
            Some(id) => ctx.bind_framebuffer(id),
            None => ctx.unbind_framebuffer(),
        };

        let restore_viewport = match previous_viewport {
            Some(viewport) => ctx.apply_viewport(viewport),
            None => ctx.reset_viewport(),
        };

        result.and(restore_framebuffer).and(restore_viewport)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if let Some(shader) = self.shader {
            ctx.delete_shader(shader)?;

            self.shader = None;
        }

        self.enabled = false;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroyed_pass() {
        let pass = PostProcessPass {
            shader: None,
            enabled: false,
        };

        assert!(!pass.is_valid());
        assert!(pass.is_destroyed());

        assert!(matches!(
            pass.shader(),
            Err(EngineError::PostProcessPassDestroyed),
        ));
    }

    #[test]
    fn enable_pass() {
        let mut pass = PostProcessPass {
            shader: None,
            enabled: false,
        };

        pass.set_enabled(true);

        assert!(pass.is_enabled());
    }

    #[test]
    fn disable_pass() {
        let mut pass = PostProcessPass {
            shader: None,
            enabled: true,
        };

        pass.set_enabled(false);

        assert!(!pass.is_enabled());
    }

    #[test]
    fn toggle_pass() {
        let mut pass = PostProcessPass {
            shader: None,
            enabled: true,
        };

        pass.toggle();

        assert!(!pass.is_enabled());

        pass.toggle();

        assert!(pass.is_enabled());
    }

    #[test]
    fn fullscreen_render_state() {
        let state = PostProcessPass::render_state(RenderState::default());

        assert_eq!(state.polygon_mode, PolygonMode::Fill);
        assert_eq!(state.cull_mode, CullMode::None);
        assert_eq!(state.blend_mode, BlendMode::Disabled);
        assert!(!state.depth_test);
        assert!(!state.depth_write);
    }

    #[test]
    fn input_texture_unit() {
        assert_eq!(PostProcessPass::INPUT_TEXTURE_UNIT, 0);
    }

    #[test]
    fn input_texture_uniform() {
        assert_eq!(PostProcessPass::INPUT_TEXTURE_UNIFORM, "uInputTexture",);
    }
}
