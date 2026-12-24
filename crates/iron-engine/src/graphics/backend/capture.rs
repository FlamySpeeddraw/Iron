use super::BackendError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuCaptureStatus {
    pub tool: &'static str,
    pub capturing: bool,
    pub completed: u32,
}

pub(super) fn unavailable() -> BackendError {
    BackendError("No compatible GPU capture tool attached".into())
}
