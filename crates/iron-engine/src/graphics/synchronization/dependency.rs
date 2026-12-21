use crate::graphics::resources::RendererId;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuFencePoint {
    pub(crate) owner: RendererId,
    pub(crate) submission: u64,
}
impl GpuFencePoint {
    pub fn submission(self) -> u64 {
        self.submission
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuSemaphore {
    pub(crate) owner: RendererId,
    pub(crate) serial: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuQueue {
    Graphics,
    Transfer,
}
