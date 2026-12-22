use super::{BackendError, BackendResult, GraphicsResourceBackend, Program, VulkanBackend};
use crate::graphics::backend::FrameProgramId;

impl VulkanBackend {
    pub(super) fn install_program(&mut self, program: Program) {
        self.stats.buffer_bytes = program.resources.storage.size;
        self.stats.texture_bytes = program.resources.texture.bytes();
        if let Some(previous) = self.program.replace(program)
            && let Some(id) = previous.retained
        {
            self.saved.insert(id, previous);
        }
    }

    pub(super) fn activate_saved(&mut self, id: FrameProgramId) -> BackendResult<()> {
        if self.retained_program() == Some(id) {
            self.active()?;
            return Ok(());
        }
        if !self.saved.contains_key(&id) {
            return Err(BackendError("Unknown frame program".into()));
        }
        self.wait_for_submission()?;
        let program = self.saved.remove(&id).unwrap();
        self.install_program(program);
        Ok(())
    }
}
