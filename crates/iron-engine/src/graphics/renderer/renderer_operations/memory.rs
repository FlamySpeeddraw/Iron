use super::super::Renderer;
use crate::{
    EngineError, EngineResult, GpuAllocationId, GpuAllocationInfo, GpuHeapDescriptor, GpuHeapId,
    GpuHeapKind, GpuHeapStatistics, GpuMemoryType,
    graphics::{
        buffers::{ShaderStorageBuffer, UniformBuffer},
        memory::{GpuHeap, HeapBuffer},
    },
};

impl Renderer {
    pub(crate) fn create_gpu_heap(
        &mut self,
        descriptor: GpuHeapDescriptor,
    ) -> EngineResult<GpuHeapId> {
        let caps = &self.capabilities;
        let (supported, alignment, max_block) = match descriptor.kind {
            GpuHeapKind::UniformBuffer => (
                caps.supports_ubo,
                caps.uniform_buffer_offset_alignment,
                caps.max_uniform_block_size,
            ),
            GpuHeapKind::StorageBuffer => (
                caps.supports_ssbo,
                caps.shader_storage_buffer_offset_alignment,
                caps.max_shader_storage_block_size,
            ),
        };
        if !supported || alignment == 0 || max_block == 0 {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "GPU buffer range binding",
            });
        }
        let size = descriptor.size;
        if size == 0 || size > i32::MAX as usize {
            return Err(EngineError::InvalidGpuAllocation { size, alignment });
        }
        self.check_budget(size as u64)?;
        self.check_gl_error()?;
        let hint = match descriptor.memory_type {
            GpuMemoryType::DevicePreferred => glow::STATIC_COPY,
            GpuMemoryType::Upload => glow::DYNAMIC_DRAW,
            GpuMemoryType::Readback => glow::DYNAMIC_READ,
        };
        let buffer = match descriptor.kind {
            GpuHeapKind::UniformBuffer => {
                let buffer = UniformBuffer::with_hint(&self.gl, size, hint)?;
                HeapBuffer::Uniform(self.uniform_buffers.insert(buffer))
            }
            GpuHeapKind::StorageBuffer => {
                let buffer = ShaderStorageBuffer::with_hint(&self.gl, size, hint)?;
                HeapBuffer::Storage(self.shader_storage_buffers.insert(buffer))
            }
        };
        self.profiler.record_resource_creation();
        Ok(self
            .heaps
            .insert(GpuHeap::new(descriptor, buffer, alignment, max_block)))
    }

    fn gpu_heap(&self, id: GpuHeapId) -> EngineResult<&GpuHeap> {
        self.heaps
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn gpu_heap_statistics(&self, id: GpuHeapId) -> EngineResult<GpuHeapStatistics> {
        Ok(self.gpu_heap(id)?.statistics())
    }

    pub(crate) fn gpu_heap_descriptor(&self, id: GpuHeapId) -> EngineResult<GpuHeapDescriptor> {
        Ok(self.gpu_heap(id)?.descriptor)
    }

    pub(crate) fn delete_gpu_heap(&mut self, id: GpuHeapId) -> EngineResult<()> {
        let heap = self.gpu_heap(id)?;
        if heap.statistics().allocations != 0 {
            return Err(EngineError::ResourceInUse);
        }
        match heap.buffer {
            HeapBuffer::Uniform(buffer) => self.delete_uniform_buffer(buffer)?,
            HeapBuffer::Storage(buffer) => self.delete_shader_storage_buffer(buffer)?,
        }
        self.heaps.remove(id);
        Ok(())
    }

    pub(crate) fn allocate_gpu_memory(
        &mut self,
        heap: GpuHeapId,
        size: usize,
        alignment: usize,
    ) -> EngineResult<GpuAllocationId> {
        let info = self
            .heaps
            .get_mut(heap)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .allocate(heap, size, alignment)?;
        Ok(self.allocations.insert(info))
    }

    pub(crate) fn gpu_allocation_info(
        &self,
        id: GpuAllocationId,
    ) -> EngineResult<GpuAllocationInfo> {
        self.allocations
            .get(id)
            .copied()
            .ok_or(EngineError::InvalidGraphicsResource)
    }

    pub(crate) fn free_gpu_memory(&mut self, id: GpuAllocationId) -> EngineResult<()> {
        let info = self.gpu_allocation_info(id)?;
        match self.gpu_heap(info.heap)?.buffer {
            HeapBuffer::Uniform(_) => {
                while let Some(binding) = self
                    .uniform_buffer_bindings
                    .iter()
                    .find_map(|(&k, &(_, range))| (range == Some(id)).then_some(k))
                {
                    self.unbind_uniform_buffer(binding)?;
                }
            }
            HeapBuffer::Storage(_) => {
                while let Some(binding) = self
                    .shader_storage_buffer_bindings
                    .iter()
                    .find_map(|(&k, &(_, range))| (range == Some(id)).then_some(k))
                {
                    self.unbind_shader_storage_buffer(binding)?;
                }
            }
        }
        self.heaps
            .get_mut(info.heap)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .release(info);
        self.allocations.remove(id);
        Ok(())
    }

    pub(crate) fn write_gpu_memory(
        &mut self,
        id: GpuAllocationId,
        offset: usize,
        data: &[u8],
    ) -> EngineResult<()> {
        let info = self.gpu_allocation_info(id)?;
        let address = info.address(offset, data.len())?;
        match self.gpu_heap(info.heap)?.buffer {
            HeapBuffer::Uniform(buffer) => self.update_uniform_buffer(buffer, address, data),
            HeapBuffer::Storage(buffer) => self.update_shader_storage_buffer(buffer, address, data),
        }
    }

    pub(crate) fn read_gpu_memory(
        &mut self,
        id: GpuAllocationId,
        offset: usize,
        data: &mut [u8],
    ) -> EngineResult<()> {
        let info = self.gpu_allocation_info(id)?;
        let address = info.address(offset, data.len())?;
        match self.gpu_heap(info.heap)?.buffer {
            HeapBuffer::Storage(buffer) => self.read_shader_storage_buffer(buffer, address, data),
            HeapBuffer::Uniform(buffer) => {
                self.check_gl_error()?;
                let buffer = self
                    .uniform_buffers
                    .get(buffer)
                    .ok_or(EngineError::InvalidGraphicsResource)?;
                let start = self.profiler.transfer_start();
                buffer.read(&self.gl, address, data)?;
                self.profiler.record_readback(start, data.len());
                Ok(())
            }
        }
    }

    pub(crate) fn bind_gpu_allocation(
        &mut self,
        id: GpuAllocationId,
        binding: u32,
    ) -> EngineResult<()> {
        let info = self.gpu_allocation_info(id)?;
        match self.gpu_heap(info.heap)?.buffer {
            HeapBuffer::Uniform(buffer) => {
                self.validate_uniform_binding(binding)?;
                let key = (buffer, Some(id));
                if self.uniform_buffer_bindings.get(&binding) == Some(&key) {
                    return Ok(());
                }
                self.check_gl_error()?;
                self.uniform_buffers
                    .get(buffer)
                    .ok_or(EngineError::InvalidGraphicsResource)?
                    .bind_range(&self.gl, binding, info.offset, info.size);
                self.check_gl_error()?;
                self.uniform_buffer_bindings.insert(binding, key);
            }
            HeapBuffer::Storage(buffer) => {
                self.validate_shader_storage_binding(binding)?;
                let key = (buffer, Some(id));
                if self.shader_storage_buffer_bindings.get(&binding) == Some(&key) {
                    return Ok(());
                }
                self.check_gl_error()?;
                self.shader_storage_buffers
                    .get(buffer)
                    .ok_or(EngineError::InvalidGraphicsResource)?
                    .bind_range(&self.gl, binding, info.offset, info.size);
                self.check_gl_error()?;
                self.shader_storage_buffer_bindings.insert(binding, key);
            }
        }
        Ok(())
    }
}
