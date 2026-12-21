#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderResourceLifetime {
    External,
    Persistent,
    #[default]
    Transient,
}

impl RenderResourceLifetime {
    pub const fn is_external(self) -> bool {
        matches!(self, Self::External)
    }

    pub const fn is_persistent(self) -> bool {
        matches!(self, Self::Persistent)
    }

    pub const fn is_transient(self) -> bool {
        matches!(self, Self::Transient)
    }

    pub const fn is_graph_owned(self) -> bool {
        matches!(self, Self::Persistent | Self::Transient)
    }

    pub const fn supports_aliasing(self) -> bool {
        matches!(self, Self::Transient)
    }
}
