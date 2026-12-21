use crate::{EngineError, EngineResult, ResourceId};

pub enum GpuHeapResource {}
pub enum GpuAllocationResource {}
pub type GpuHeapId = ResourceId<GpuHeapResource>;
pub type GpuAllocationId = ResourceId<GpuAllocationResource>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMemoryType {
    DevicePreferred,
    Upload,
    Readback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuHeapKind {
    UniformBuffer,
    StorageBuffer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AllocationStrategy {
    #[default]
    FirstFit,
    BestFit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuHeapDescriptor {
    pub memory_type: GpuMemoryType,
    pub size: usize,
    pub kind: GpuHeapKind,
    pub strategy: AllocationStrategy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuAllocationInfo {
    pub heap: GpuHeapId,
    pub offset: usize,
    pub size: usize,
    pub alignment: usize,
}

impl GpuAllocationInfo {
    pub(crate) fn address(self, offset: usize, size: usize) -> EngineResult<usize> {
        if offset > self.size || size > self.size - offset {
            return Err(EngineError::GpuAllocationOutOfBounds {
                offset,
                size,
                capacity: self.size,
            });
        }
        Ok(self.offset + offset)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuHeapStatistics {
    pub capacity: usize,
    pub allocated_bytes: usize,
    pub free_bytes: usize,
    pub largest_free_block: usize,
    pub free_blocks: usize,
    pub allocations: usize,
    pub peak_allocated_bytes: usize,
}

impl GpuHeapStatistics {
    pub fn fragmentation(self) -> f64 {
        if self.free_bytes == 0 {
            0.0
        } else {
            1.0 - self.largest_free_block as f64 / self.free_bytes as f64
        }
    }
}
