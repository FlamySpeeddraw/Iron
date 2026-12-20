use crate::BlendMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum RenderPhase {
    #[default]
    Opaque,
    AlphaMasked,
    Transparent,
}

impl RenderPhase {
    pub const COUNT: usize = 3;

    pub const ALL: [Self; Self::COUNT] = [Self::Opaque, Self::AlphaMasked, Self::Transparent];

    pub const fn from_blend_mode(blend_mode: BlendMode) -> Self {
        match blend_mode {
            BlendMode::Disabled => Self::Opaque,
            BlendMode::Alpha | BlendMode::Additive | BlendMode::Multiply => Self::Transparent,
        }
    }

    pub const fn is_opaque(self) -> bool {
        matches!(self, Self::Opaque)
    }

    pub const fn is_alpha_masked(self) -> bool {
        matches!(self, Self::AlphaMasked)
    }

    pub const fn is_transparent(self) -> bool {
        matches!(self, Self::Transparent)
    }

    pub const fn supports_batching(self) -> bool {
        !self.is_transparent()
    }
}
