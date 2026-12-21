use super::{
    GpuAllocationInfo, GpuHeapDescriptor, GpuHeapId, GpuHeapStatistics, allocator::RangeAllocator,
};
use crate::{EngineError, EngineResult, ShaderStorageBufferId, UniformBufferId};

#[derive(Clone, Copy)]
pub(crate) enum HeapBuffer {
    Uniform(UniformBufferId),
    Storage(ShaderStorageBufferId),
}

pub(crate) struct GpuHeap {
    pub(crate) buffer: HeapBuffer,
    pub(crate) descriptor: GpuHeapDescriptor,
    allocator: RangeAllocator,
    alignment: usize,
    max_block: usize,
}

impl GpuHeap {
    pub(crate) fn new(
        descriptor: GpuHeapDescriptor,
        buffer: HeapBuffer,
        alignment: usize,
        max_block: usize,
    ) -> Self {
        Self {
            buffer,
            descriptor,
            allocator: RangeAllocator::new(descriptor.size, descriptor.strategy),
            alignment,
            max_block,
        }
    }

    pub(crate) fn allocate(
        &mut self,
        heap: GpuHeapId,
        size: usize,
        alignment: usize,
    ) -> EngineResult<GpuAllocationInfo> {
        let invalid = EngineError::InvalidGpuAllocation { size, alignment };
        if size == 0 || size > self.max_block || alignment == 0 {
            return Err(invalid);
        }
        let alignment = combined_alignment(self.alignment, alignment).ok_or(invalid)?;
        let offset = self.allocator.allocate(size, alignment)?;
        Ok(GpuAllocationInfo {
            heap,
            offset,
            size,
            alignment,
        })
    }

    pub(crate) fn release(&mut self, info: GpuAllocationInfo) {
        self.allocator.release(info.offset, info.size);
    }

    pub(crate) fn statistics(&self) -> GpuHeapStatistics {
        self.allocator.statistics()
    }
}

fn combined_alignment(a: usize, b: usize) -> Option<usize> {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    (a / x).checked_mul(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combines_non_power_of_two_constraints() {
        assert_eq!(combined_alignment(256, 48), Some(768));
        assert_eq!(combined_alignment(256, 16), Some(256));
        assert_eq!(combined_alignment(2, usize::MAX), None);
    }
}
