use super::{BackendError, BackendResult, Swapchain, VulkanBackend, graph_targets::GraphTargets};
use crate::backend::RecoveryState;
use ash::vk;

#[derive(Debug)]
pub(super) enum SurfaceError {
    Retry,
    Recreate(BackendError),
    Other(BackendError),
}

impl From<vk::Result> for SurfaceError {
    fn from(error: vk::Result) -> Self {
        match error {
            vk::Result::ERROR_OUT_OF_DATE_KHR => Self::Retry,
            vk::Result::ERROR_SURFACE_LOST_KHR
            | vk::Result::ERROR_DEVICE_LOST
            | vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT => Self::Recreate(error.into()),
            _ => Self::Other(error.into()),
        }
    }
}
impl From<BackendError> for SurfaceError {
    fn from(error: BackendError) -> Self {
        Self::Other(error)
    }
}
impl From<SurfaceError> for BackendError {
    fn from(error: SurfaceError) -> Self {
        match error {
            SurfaceError::Retry => BackendError("Surface not ready for swapchain creation".into()),
            SurfaceError::Recreate(e) | SurfaceError::Other(e) => e,
        }
    }
}

pub(super) fn state(
    failed: bool,
    [w, h]: [i32; 2],
    size: vk::Extent2D,
    pending: bool,
) -> RecoveryState {
    if failed {
        RecoveryState::RecreateRequired
    } else if w <= 0 || h <= 0 {
        RecoveryState::Suspended
    } else if pending || w as u32 != size.width || h as u32 != size.height {
        RecoveryState::RebuildPending
    } else {
        RecoveryState::Ready
    }
}

impl VulkanBackend {
    pub(super) fn ensure_presentation(&mut self, requested: vk::Extent2D) -> BackendResult<bool> {
        if !self.rebuild && !self.chain.retired && requested == self.chain.size {
            return Ok(true);
        }
        self.rebuild = true;
        unsafe { self.device.raw.device_wait_idle() }
            .inspect_err(|error| self.failure = Some(BackendError::from(*error).to_string()))?;
        let replacement = match Swapchain::new(
            self.device.clone(),
            requested,
            self.vsync,
            Some(&mut self.chain),
        ) {
            Ok(chain) => chain,
            Err(SurfaceError::Retry) => return Ok(false),
            Err(SurfaceError::Recreate(error)) => {
                self.failure = Some(error.to_string());
                return Err(error);
            }
            Err(SurfaceError::Other(error)) => return Err(error),
        };
        if replacement.format != self.chain.format {
            let error = BackendError("Surface format changed, recreate backend".into());
            self.failure = Some(error.to_string());
            return Err(error);
        }
        if replacement.size != self.chain.size {
            self.check_target_extent(replacement.size.width, replacement.size.height)?;
            let mut staged = Vec::new();
            for program in self
                .program
                .iter_mut()
                .chain(self.saved.values_mut())
                .filter(|p| !p.targets.colors.is_empty())
            {
                let targets =
                    GraphTargets::new(self.device.clone(), &program.plan, replacement.size)?;
                staged.push((program, targets));
            }
            for (program, targets) in staged {
                program.resources.bind_targets(&targets, &program.plan);
                program.targets = targets;
            }
        }
        self.chain = replacement;
        self.rebuild = false;
        Ok(true)
    }

    pub fn recreate(&mut self) -> BackendResult<()> {
        let (width, height) = self.window.get_size();
        if width <= 0 || height <= 0 {
            return Err(BackendError(
                "Restore the window before recreating the backend".into(),
            ));
        }
        let mut next = Self::from_glfw(
            self.glfw.clone(),
            width as u32,
            height as u32,
            &self.title,
            self.vsync,
            self.validation_requested,
        )?;
        next.budget = self.budget;
        next.asynchronous_uploads = self.asynchronous_uploads;
        next.clear_color = self.clear_color;
        next.profiler.set_enabled(self.profiler.enabled());
        next.overlay.enabled = self.overlay.enabled;
        next.overlay.origin = self.overlay.origin;
        next.overlay.pass_page = self.overlay.pass_page;
        next.set_cursor_mode(self.cursor);
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presentation_state_prioritizes_loss_and_suspension() {
        let size = vk::Extent2D {
            width: 640,
            height: 480,
        };
        assert_eq!(state(false, [640, 480], size, false), RecoveryState::Ready);
        assert_eq!(
            state(false, [800, 600], size, false),
            RecoveryState::RebuildPending
        );
        assert_eq!(
            state(false, [640, 480], size, true),
            RecoveryState::RebuildPending
        );
        assert_eq!(state(false, [640, 0], size, true), RecoveryState::Suspended);
        assert_eq!(
            state(true, [0, 0], size, true),
            RecoveryState::RecreateRequired
        );
    }
    #[test]
    fn surface_errors_have_distinct_recovery_paths() {
        assert!(matches!(
            SurfaceError::from(vk::Result::ERROR_OUT_OF_DATE_KHR),
            SurfaceError::Retry
        ));
        for code in [
            vk::Result::ERROR_DEVICE_LOST,
            vk::Result::ERROR_SURFACE_LOST_KHR,
        ] {
            assert!(matches!(
                SurfaceError::from(code),
                SurfaceError::Recreate(_)
            ));
        }
        assert!(matches!(
            SurfaceError::from(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY),
            SurfaceError::Other(_)
        ));
    }
}
