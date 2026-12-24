use super::{
    BackendError, BackendResult, Commands, VulkanBackend, resources::Storage, texture::Texture,
};
use crate::{
    ShaderStorageBufferId, TextureId,
    backend::{UploadBackend, UploadData, UploadedResource},
};

pub(super) enum Target {
    Texture(TextureId, Texture, Storage),
    Storage(ShaderStorageBufferId, Storage),
}

pub(super) struct Pending {
    commands: Commands,
    pub(super) target: Target,
}

impl Pending {
    pub fn statistics(&self) -> (usize, u64) {
        match &self.target {
            Target::Texture(_, image, staging) => (2, image.bytes() + staging.size as u64),
            Target::Storage(_, buffer) => (1, buffer.size as u64),
        }
    }
}

impl UploadBackend for VulkanBackend {
    fn begin_upload(&mut self, data: UploadData<'_>) -> BackendResult<()> {
        if self.upload.is_some() || self.failure.is_some() {
            return Err(BackendError("Upload queue unavailable".into()));
        }
        let commands = Commands::new(self.device.clone())?;
        let target = match data {
            UploadData::Texture(source) => {
                if !self.supports_image(source) {
                    return Err(BackendError("Unsupported sampled image".into()));
                }
                let bytes = source.data();
                if let Some(budget) = self.budget
                    && !budget.can_allocate(
                        self.device().resource_statistics(),
                        (bytes.len() as u64).saturating_mul(2),
                    )
                {
                    return Err(BackendError("Texture staging budget exceeded".into()));
                }
                let staging = Storage::new(self.device.clone(), bytes.len())?;
                staging.mapped(bytes.len(), |ptr| unsafe {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len())
                })?;
                let id = self.allocate_image(source.size(), Some(source))?;
                let texture = self.textures.remove(&id).unwrap();
                commands.submit_texture(&texture, staging.buffer, true)?;
                Target::Texture(id, texture, staging)
            }
            UploadData::Storage(bytes) => {
                let id = self.allocate_storage(bytes.len())?;
                let storage = self.buffers.remove(&id).unwrap();
                commands.upload(storage.buffer, bytes)?;
                Target::Storage(id, storage)
            }
        };
        self.upload = Some(Pending { commands, target });
        Ok(())
    }

    fn poll_upload(&mut self) -> BackendResult<Option<UploadedResource>> {
        let pending = self
            .upload
            .as_ref()
            .ok_or_else(|| BackendError("No pending upload".into()))?;
        if !unsafe { self.device.raw.get_fence_status(pending.commands.done) }? {
            return Ok(None);
        }
        let resource = match self.upload.take().unwrap().target {
            Target::Texture(id, mut image, _) => {
                image.initialized = true;
                self.textures.insert(id, image);
                UploadedResource::Texture(id)
            }
            Target::Storage(id, buffer) => {
                self.buffers.insert(id, buffer);
                UploadedResource::Storage(id)
            }
        };
        Ok(Some(resource))
    }

    fn texture_bound(&self, id: TextureId) -> bool {
        self.program
            .iter()
            .chain(self.saved.values())
            .chain(self.retired.iter())
            .any(|p| p.resources.sampled == Some(id))
    }
    fn release_stream_texture(&mut self, id: TextureId) -> BackendResult<()> {
        if self.texture_bound(id) {
            self.wait_for_submission()?;
            for program in self.program.iter_mut().chain(self.saved.values_mut()) {
                if program.resources.sampled == Some(id) {
                    self.generation = self
                        .generation
                        .checked_add(1)
                        .ok_or_else(|| BackendError("Resource generation overflow".into()))?;
                    program.resources.bind_sampled(None);
                    program.generation = self.generation;
                }
            }
        }
        super::GraphicsResourceBackend::destroy_texture(self, id)
    }
    fn cancel_upload(&mut self) -> BackendResult<()> {
        if let Some(pending) = &self.upload {
            pending.commands.wait()?;
            self.upload.take();
        }
        Ok(())
    }
}
