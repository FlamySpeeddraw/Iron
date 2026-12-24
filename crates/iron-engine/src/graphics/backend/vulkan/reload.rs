use super::{BackendError, BackendResult, VulkanBackend};
use crate::{
    SampledTexture, TextureId,
    backend::{ReloadBackend, ShaderSlot},
};

impl ReloadBackend for VulkanBackend {
    fn replace_program<T>(
        &mut self,
        build: impl FnOnce(&mut dyn crate::backend::RendererBackend) -> BackendResult<T>,
    ) -> BackendResult<T> {
        use super::GraphicsResourceBackend;
        self.wait_for_submission()?;
        let retained = self.active()?.retained;
        let old = self.retain_program()?;
        self.saved.insert(old, self.program.take().unwrap());
        let result = build(self).and_then(|value| {
            if self.program.is_none() || self.retained_program() == Some(old) {
                return Err(BackendError("Expected a new frame program".into()));
            }
            Ok(value)
        });
        self.cache.reload.record(None, &result);
        if result.is_err() {
            self.select_program(old)?;
            self.program.as_mut().unwrap().retained = retained;
        } else if retained.is_none() {
            self.destroy_program(old)?;
        }
        result
    }
    fn replace_shader(&mut self, slot: ShaderSlot, source: &str) -> BackendResult<()> {
        let result: BackendResult<()> = (|| {
            let program = self.active()?;
            let layout = program.resources.layout;
            let old = program.pipeline_entry.clone();
            let candidate = self
                .cache
                .replace(self.device.clone(), layout, &old, slot, source)?;
            self.wait_for_submission()?;
            self.program.as_mut().unwrap().pipeline_entry = candidate;
            Ok(())
        })();
        self.cache.reload.record(Some(slot), &result);
        result
    }

    fn replace_sampled_texture(
        &mut self,
        id: TextureId,
        source: &SampledTexture,
    ) -> BackendResult<()> {
        if !self
            .textures
            .get(&id)
            .is_some_and(|t| t.sampled.is_some() && t.initialized)
        {
            return Err(BackendError("Unknown sampled texture".into()));
        }
        let temporary = source.upload(self)?;
        let mut replacement = self.textures.remove(&temporary).unwrap();
        if let Some(name) = &self.textures[&id].label {
            replacement.set_label(name.clone())?;
        }
        let view = replacement.view;
        for program in self.program.iter_mut().chain(self.saved.values_mut()) {
            if program.resources.sampled == Some(id) {
                program.resources.bind_sampled(Some((id, view)));
            }
        }
        self.textures.insert(id, replacement);
        Ok(())
    }
}

impl crate::ShaderReload {
    fn record<T>(&mut self, slot: Option<ShaderSlot>, result: &BackendResult<T>) {
        self.slot = slot;
        self.last_error = result.as_ref().err().map(ToString::to_string);
        if result.is_ok() {
            self.successes += 1;
        } else {
            self.failures += 1;
        }
    }
}
