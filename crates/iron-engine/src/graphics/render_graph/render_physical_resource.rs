use crate::{
    BufferUsage, RenderContext, RenderTarget, RenderTargetConfig, ShaderStorageBufferId,
    TextureConfig, TextureFormat, TextureId, UniformBufferId,
};

use super::{RenderGraphError, RenderGraphResult, RenderResourceDescriptor, RenderResourceKind};

#[derive(Debug)]
pub enum RenderPhysicalResource {
    Texture(TextureId),
    RenderTarget(RenderTarget),
    UniformBuffer(UniformBufferId),
    ShaderStorageBuffer(ShaderStorageBufferId),
    Destroyed,
}

impl RenderPhysicalResource {
    pub fn allocate(
        ctx: &mut RenderContext<'_>,
        descriptor: RenderResourceDescriptor,
        size: Option<(u32, u32)>,
    ) -> RenderGraphResult<Self> {
        if !descriptor.is_valid() || descriptor.is_external() {
            return Err(RenderGraphError::InvalidAllocation);
        }

        match descriptor {
            RenderResourceDescriptor::Texture { format, .. } => {
                let (width, height) = size.ok_or(RenderGraphError::InvalidAllocation)?;

                let config = if format == TextureFormat::Depth32F {
                    TextureConfig::shadow_map()
                } else {
                    TextureConfig::render_target()
                };

                let texture = ctx.create_empty_texture_2d(width, height, format, config)?;

                Ok(Self::Texture(texture))
            }

            RenderResourceDescriptor::RenderTarget {
                color_format,
                depth,
                ..
            } => {
                let (width, height) = size.ok_or(RenderGraphError::InvalidAllocation)?;

                let mut config =
                    RenderTargetConfig::new(width, height).with_color_format(color_format);

                if !depth {
                    config = config.without_depth();
                }

                Ok(Self::RenderTarget(RenderTarget::new(ctx, config)?))
            }

            RenderResourceDescriptor::UniformBuffer { size, .. } => Ok(Self::UniformBuffer(
                ctx.create_uniform_buffer(size, BufferUsage::Dynamic)?,
            )),

            RenderResourceDescriptor::ShaderStorageBuffer { size, .. } => {
                Ok(Self::ShaderStorageBuffer(
                    ctx.create_shader_storage_buffer(size, BufferUsage::Dynamic)?,
                ))
            }
        }
    }

    pub const fn kind(&self) -> Option<RenderResourceKind> {
        match self {
            Self::Texture(_) => Some(RenderResourceKind::Texture),
            Self::RenderTarget(_) => Some(RenderResourceKind::RenderTarget),
            Self::UniformBuffer(_) => Some(RenderResourceKind::UniformBuffer),
            Self::ShaderStorageBuffer(_) => Some(RenderResourceKind::ShaderStorageBuffer),
            Self::Destroyed => None,
        }
    }

    pub fn texture(&self) -> Option<TextureId> {
        match self {
            Self::Texture(id) => Some(*id),
            Self::RenderTarget(target) => target.color_texture().ok(),
            _ => None,
        }
    }

    pub fn render_target(&self) -> Option<&RenderTarget> {
        match self {
            Self::RenderTarget(target) => Some(target),
            _ => None,
        }
    }

    pub const fn uniform_buffer(&self) -> Option<UniformBufferId> {
        match self {
            Self::UniformBuffer(id) => Some(*id),
            _ => None,
        }
    }

    pub const fn shader_storage_buffer(&self) -> Option<ShaderStorageBufferId> {
        match self {
            Self::ShaderStorageBuffer(id) => Some(*id),
            _ => None,
        }
    }

    pub const fn is_destroyed(&self) -> bool {
        matches!(self, Self::Destroyed)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> RenderGraphResult<()> {
        match self {
            Self::Texture(id) => ctx.delete_texture(*id)?,
            Self::RenderTarget(target) => target.destroy(ctx)?,
            Self::UniformBuffer(id) => ctx.delete_uniform_buffer(*id)?,
            Self::ShaderStorageBuffer(id) => {
                ctx.delete_shader_storage_buffer(*id)?;
            }
            Self::Destroyed => return Ok(()),
        }

        *self = Self::Destroyed;

        Ok(())
    }
}
