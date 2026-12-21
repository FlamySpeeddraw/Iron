#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuFenceStatus {
    Pending,
    Signaled,
    Failed,
}

impl GpuFenceStatus {
    pub const fn is_pending(self) -> bool {
        matches!(self, Self::Pending)
    }

    pub const fn is_signaled(self) -> bool {
        matches!(self, Self::Signaled)
    }

    pub const fn is_failed(self) -> bool {
        matches!(self, Self::Failed)
    }
}
