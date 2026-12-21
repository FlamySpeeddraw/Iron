#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceStatus {
    #[default]
    Alive,
    PendingDestruction,
    Destroyed,
}

impl ResourceStatus {
    pub const fn is_alive(self) -> bool {
        matches!(self, Self::Alive)
    }

    pub const fn is_pending_destruction(self) -> bool {
        matches!(self, Self::PendingDestruction)
    }

    pub const fn is_destroyed(self) -> bool {
        matches!(self, Self::Destroyed)
    }

    pub const fn is_allocated(self) -> bool {
        !self.is_destroyed()
    }
}
