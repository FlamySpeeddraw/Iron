use super::super::RenderContext;
use crate::{
    EngineResult, GpuAllocationId, GpuAllocationInfo, GpuHeapDescriptor, GpuHeapId,
    GpuHeapStatistics,
};

impl RenderContext<'_> {
    pub fn create_gpu_heap(&mut self, descriptor: GpuHeapDescriptor) -> EngineResult<GpuHeapId> {
        self.ensure_current();
        self.renderer.create_gpu_heap(descriptor)
    }

    pub fn gpu_heap_descriptor(&self, id: GpuHeapId) -> EngineResult<GpuHeapDescriptor> {
        self.renderer.gpu_heap_descriptor(id)
    }

    pub fn gpu_heap_statistics(&self, id: GpuHeapId) -> EngineResult<GpuHeapStatistics> {
        self.renderer.gpu_heap_statistics(id)
    }

    pub fn delete_gpu_heap(&mut self, id: GpuHeapId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_gpu_heap(id)
    }

    pub fn allocate_gpu_memory(
        &mut self,
        heap: GpuHeapId,
        size: usize,
        alignment: usize,
    ) -> EngineResult<GpuAllocationId> {
        self.renderer.allocate_gpu_memory(heap, size, alignment)
    }

    pub fn gpu_allocation_info(&self, id: GpuAllocationId) -> EngineResult<GpuAllocationInfo> {
        self.renderer.gpu_allocation_info(id)
    }

    pub fn free_gpu_memory(&mut self, id: GpuAllocationId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.free_gpu_memory(id)
    }

    pub fn bind_gpu_allocation(&mut self, id: GpuAllocationId, binding: u32) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_gpu_allocation(id, binding)
    }

    pub fn write_gpu_memory(
        &mut self,
        id: GpuAllocationId,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.write_gpu_memory(id, offset, data)
    }

    pub fn read_gpu_memory(
        &mut self,
        id: GpuAllocationId,
        offset: usize,
        data: &mut [u8],
    ) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.read_gpu_memory(id, offset, data)
    }
}
