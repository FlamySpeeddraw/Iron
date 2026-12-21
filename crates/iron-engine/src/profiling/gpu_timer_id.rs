#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuTimerId {
    pub(crate) owner: u64,
    pub(crate) value: u64,
}
