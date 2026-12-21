#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GpuTransferStatistics {
    pub queue_waits: u64,
    pub staging_bytes: u64,
    pub slot_bytes: usize,
    pub slots: usize,
    pub submitted_groups: u64,
    pub completed_groups: u64,
    pub staged_commands: u64,
    pub direct_commands: u64,
    pub staged_bytes: u64,
    pub slot_reuses: u64,
    pub peak_in_flight: usize,
}
