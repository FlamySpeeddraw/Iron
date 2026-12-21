#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderResourceKind {
    Texture,
    RenderTarget,
    UniformBuffer,
    ShaderStorageBuffer,
}

impl RenderResourceKind {
    pub const fn is_texture(self) -> bool {
        matches!(self, Self::Texture)
    }

    pub const fn is_render_target(self) -> bool {
        matches!(self, Self::RenderTarget)
    }

    pub const fn is_buffer(self) -> bool {
        matches!(self, Self::UniformBuffer | Self::ShaderStorageBuffer)
    }

    pub const fn is_image(self) -> bool {
        matches!(self, Self::Texture | Self::RenderTarget)
    }
}
