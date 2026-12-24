use super::{BackendError, BackendResult, VulkanBackend, resources::Storage};
use crate::ShaderStorageBufferId;

impl VulkanBackend {
    pub(super) fn allocate_storage(&mut self, size: usize) -> BackendResult<ShaderStorageBufferId> {
        if self.failure.is_some() {
            return Err(BackendError("Backend requires recreation".into()));
        }
        if let Some(budget) = self.budget
            && !budget.can_allocate(self.device().resource_statistics(), size as u64)
        {
            return Err(BackendError("Storage buffer budget exceeded".into()));
        }
        let generation = self
            .next_buffer
            .checked_add(1)
            .ok_or_else(|| BackendError("Storage generation overflow".into()))?;
        let id = crate::ResourceId::new(self.owner, generation, generation);
        let storage = Storage::new(self.device.clone(), size)?;
        self.buffers.insert(id, storage);
        self.next_buffer = generation;
        Ok(id)
    }
    pub(super) fn exchange_storage(&mut self, id: ShaderStorageBufferId) -> BackendResult<()> {
        let size = self.active()?.resources.storage.size;
        let buffer = self
            .buffers
            .get(&id)
            .ok_or_else(|| BackendError("Unknown storage buffer".into()))?;
        if buffer.size != size {
            return Err(BackendError("Storage sizes must match".into()));
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| BackendError("Resource generation overflow".into()))?;
        self.wait_for_submission()?;
        self.program
            .as_mut()
            .unwrap()
            .resources
            .swap_storage(self.buffers.get_mut(&id).unwrap());
        self.generation = generation;
        self.program.as_mut().unwrap().generation = generation;
        Ok(())
    }
}
