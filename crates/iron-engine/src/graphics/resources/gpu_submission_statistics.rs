#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GpuSubmissionStatistics {
    pub last_submission: u64,
    pub completed_submission: u64,
    pub pending_fences: usize,
    pub deferred_resources: usize,
}

impl GpuSubmissionStatistics {
    pub const fn pending_submissions(self) -> u64 {
        self.last_submission
            .saturating_sub(self.completed_submission)
    }

    pub const fn is_idle(self) -> bool {
        self.pending_fences == 0 && self.deferred_resources == 0
    }
}
