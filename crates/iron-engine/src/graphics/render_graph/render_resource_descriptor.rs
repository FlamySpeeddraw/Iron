use crate::TextureFormat;

use super::{RenderResourceKind, RenderResourceLifetime, RenderResourceSize};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderResourceDescriptor {
    Texture {
        size: RenderResourceSize,
        format: TextureFormat,
        lifetime: RenderResourceLifetime,
    },
    RenderTarget {
        size: RenderResourceSize,
        color_format: TextureFormat,
        depth: bool,
        lifetime: RenderResourceLifetime,
    },
    UniformBuffer {
        size: usize,
        lifetime: RenderResourceLifetime,
    },
    ShaderStorageBuffer {
        size: usize,
        lifetime: RenderResourceLifetime,
    },
}

impl RenderResourceDescriptor {
    pub const fn texture(size: RenderResourceSize, format: TextureFormat) -> Self {
        Self::Texture {
            size,
            format,
            lifetime: RenderResourceLifetime::Transient,
        }
    }

    pub const fn render_target(
        size: RenderResourceSize,
        color_format: TextureFormat,
        depth: bool,
    ) -> Self {
        Self::RenderTarget {
            size,
            color_format,
            depth,
            lifetime: RenderResourceLifetime::Transient,
        }
    }

    pub const fn uniform_buffer(size: usize) -> Self {
        Self::UniformBuffer {
            size,
            lifetime: RenderResourceLifetime::Transient,
        }
    }

    pub const fn shader_storage_buffer(size: usize) -> Self {
        Self::ShaderStorageBuffer {
            size,
            lifetime: RenderResourceLifetime::Transient,
        }
    }

    pub const fn kind(self) -> RenderResourceKind {
        match self {
            Self::Texture { .. } => RenderResourceKind::Texture,
            Self::RenderTarget { .. } => RenderResourceKind::RenderTarget,
            Self::UniformBuffer { .. } => RenderResourceKind::UniformBuffer,
            Self::ShaderStorageBuffer { .. } => RenderResourceKind::ShaderStorageBuffer,
        }
    }

    pub const fn lifetime(self) -> RenderResourceLifetime {
        match self {
            Self::Texture { lifetime, .. }
            | Self::RenderTarget { lifetime, .. }
            | Self::UniformBuffer { lifetime, .. }
            | Self::ShaderStorageBuffer { lifetime, .. } => lifetime,
        }
    }

    pub const fn with_lifetime(mut self, value: RenderResourceLifetime) -> Self {
        match &mut self {
            Self::Texture { lifetime, .. }
            | Self::RenderTarget { lifetime, .. }
            | Self::UniformBuffer { lifetime, .. }
            | Self::ShaderStorageBuffer { lifetime, .. } => {
                *lifetime = value;
            }
        }

        self
    }

    pub const fn external(self) -> Self {
        self.with_lifetime(RenderResourceLifetime::External)
    }

    pub const fn persistent(self) -> Self {
        self.with_lifetime(RenderResourceLifetime::Persistent)
    }

    pub const fn transient(self) -> Self {
        self.with_lifetime(RenderResourceLifetime::Transient)
    }

    pub const fn image_size(self) -> Option<RenderResourceSize> {
        match self {
            Self::Texture { size, .. } | Self::RenderTarget { size, .. } => Some(size),

            _ => None,
        }
    }

    pub const fn buffer_size(self) -> Option<usize> {
        match self {
            Self::UniformBuffer { size, .. } | Self::ShaderStorageBuffer { size, .. } => Some(size),

            _ => None,
        }
    }

    pub const fn texture_format(self) -> Option<TextureFormat> {
        match self {
            Self::Texture { format, .. } => Some(format),

            Self::RenderTarget { color_format, .. } => Some(color_format),

            _ => None,
        }
    }

    pub const fn has_depth_attachment(self) -> bool {
        matches!(self, Self::RenderTarget { depth: true, .. })
    }

    pub const fn is_external(self) -> bool {
        self.lifetime().is_external()
    }

    pub const fn is_persistent(self) -> bool {
        self.lifetime().is_persistent()
    }

    pub const fn is_transient(self) -> bool {
        self.lifetime().is_transient()
    }

    pub fn is_valid(self) -> bool {
        match self {
            Self::Texture { size, .. } => size.is_valid(),

            Self::RenderTarget {
                size, color_format, ..
            } => size.is_valid() && color_format != TextureFormat::Depth32F,

            Self::UniformBuffer { size, .. } | Self::ShaderStorageBuffer { size, .. } => {
                size > 0 && size <= i32::MAX as usize
            }
        }
    }

    pub fn resolve_size(
        self,
        framebuffer_width: u32,
        framebuffer_height: u32,
    ) -> Option<(u32, u32)> {
        self.image_size()?
            .resolve(framebuffer_width, framebuffer_height)
    }
}
