use crate::{
    EngineError, EngineResult, FramebufferConfig, FramebufferId, RenderContext, RenderbufferId,
    TextureId,
};

use super::RenderTargetConfig;

#[derive(Debug)]
pub struct RenderTarget {
    config: RenderTargetConfig,
    framebuffer: Option<FramebufferId>,
    color_texture: Option<TextureId>,
    depth_buffer: Option<RenderbufferId>,
}

impl RenderTarget {
    pub fn new(ctx: &mut RenderContext<'_>, config: RenderTargetConfig) -> EngineResult<Self> {
        if !config.is_valid() {
            return Err(EngineError::InvalidRenderTargetConfig);
        }

        let color_texture = ctx.create_empty_texture_2d(
            config.width,
            config.height,
            config.color_format,
            config.texture_config,
        )?;

        let depth_buffer = match config.depth_format {
            Some(format) => match ctx.create_renderbuffer(config.width, config.height, format) {
                Ok(id) => Some(id),
                Err(error) => {
                    let _ = ctx.delete_texture(color_texture);

                    return Err(error);
                }
            },

            None => None,
        };

        let framebuffer_config = match depth_buffer {
            Some(depth) => FramebufferConfig::color_depth(color_texture, depth),

            None => FramebufferConfig::color(color_texture),
        };

        let framebuffer = match ctx.create_framebuffer(framebuffer_config) {
            Ok(id) => id,

            Err(error) => {
                if let Some(depth) = depth_buffer {
                    let _ = ctx.delete_renderbuffer(depth);
                }

                let _ = ctx.delete_texture(color_texture);

                return Err(error);
            }
        };

        Ok(Self {
            config,
            framebuffer: Some(framebuffer),
            color_texture: Some(color_texture),
            depth_buffer,
        })
    }

    pub fn config(&self) -> RenderTargetConfig {
        self.config
    }

    pub fn width(&self) -> u32 {
        self.config.width
    }

    pub fn height(&self) -> u32 {
        self.config.height
    }

    pub fn size(&self) -> (u32, u32) {
        self.config.size()
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.config.aspect_ratio()
    }

    pub fn framebuffer(&self) -> EngineResult<FramebufferId> {
        self.framebuffer.ok_or(EngineError::RenderTargetDestroyed)
    }

    pub fn color_texture(&self) -> EngineResult<TextureId> {
        self.color_texture.ok_or(EngineError::RenderTargetDestroyed)
    }

    pub fn depth_buffer(&self) -> Option<RenderbufferId> {
        self.depth_buffer
    }

    pub fn has_depth(&self) -> bool {
        self.depth_buffer.is_some()
    }

    pub fn is_valid(&self) -> bool {
        self.framebuffer.is_some()
            && self.color_texture.is_some()
            && (!self.config.has_depth() || self.depth_buffer.is_some())
    }

    pub fn is_destroyed(&self) -> bool {
        self.framebuffer.is_none() && self.color_texture.is_none() && self.depth_buffer.is_none()
    }

    pub fn is_bound(&self, ctx: &RenderContext<'_>) -> bool {
        self.framebuffer.is_some() && ctx.active_framebuffer() == self.framebuffer
    }

    pub fn bind(&self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        ctx.bind_framebuffer(self.framebuffer()?)
    }

    pub fn render<F>(&self, ctx: &mut RenderContext<'_>, render: F) -> EngineResult<()>
    where
        F: FnOnce(&mut RenderContext<'_>) -> EngineResult<()>,
    {
        if self.is_bound(ctx) {
            return Err(EngineError::RenderTargetAlreadyBound);
        }

        let previous_framebuffer = ctx.active_framebuffer();
        let previous_viewport = ctx.viewport();
        let previous_scissor = ctx.scissor_rect();
        let previous_state = ctx.render_state();

        let result = (|| {
            self.bind(ctx)?;

            ctx.reset_viewport()?;
            ctx.disable_scissor()?;

            render(ctx)
        })();

        let restore_framebuffer = match previous_framebuffer {
            Some(id) => ctx.bind_framebuffer(id),
            None => ctx.unbind_framebuffer(),
        };

        let restore_viewport = match previous_viewport {
            Some(viewport) => ctx.apply_viewport(viewport),
            None => ctx.reset_viewport(),
        };

        let restore_scissor = ctx.restore_scissor(previous_scissor);

        ctx.set_render_state(previous_state);

        result
            .and(restore_framebuffer)
            .and(restore_viewport)
            .and(restore_scissor)
    }

    pub fn resized(
        &self,
        ctx: &mut RenderContext<'_>,
        width: u32,
        height: u32,
    ) -> EngineResult<Self> {
        if !self.is_valid() {
            return Err(EngineError::RenderTargetDestroyed);
        }

        Self::new(ctx, self.config.with_size(width, height))
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if let Some(id) = self.framebuffer {
            ctx.delete_framebuffer(id)?;
            self.framebuffer = None;
        }

        if let Some(id) = self.depth_buffer {
            ctx.delete_renderbuffer(id)?;
            self.depth_buffer = None;
        }

        if let Some(id) = self.color_texture {
            ctx.delete_texture(id)?;
            self.color_texture = None;
        }

        Ok(())
    }
}
