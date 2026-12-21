#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderPassKind {
    #[default]
    Graphics,
    Compute,
    Transfer,
    Present,
}

impl RenderPassKind {
    pub const fn is_graphics(self) -> bool {
        matches!(self, Self::Graphics)
    }

    pub const fn is_compute(self) -> bool {
        matches!(self, Self::Compute)
    }

    pub const fn is_transfer(self) -> bool {
        matches!(self, Self::Transfer)
    }

    pub const fn is_present(self) -> bool {
        matches!(self, Self::Present)
    }
}
