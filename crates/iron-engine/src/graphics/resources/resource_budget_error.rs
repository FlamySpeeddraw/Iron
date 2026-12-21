#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudgetError {
    pub limit_bytes: u64,
    pub allocated_bytes: u64,
    pub requested_bytes: u64,
}

impl std::fmt::Display for ResourceBudgetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Resource budget exceeded: allocated={}, requested={}, limit={}",
            self.allocated_bytes, self.requested_bytes, self.limit_bytes,
        )
    }
}

impl std::error::Error for ResourceBudgetError {}
