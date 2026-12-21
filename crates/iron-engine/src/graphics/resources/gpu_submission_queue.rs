use std::collections::VecDeque;

use glow::HasContext;

use super::{GpuFence, GpuFenceStatus};

#[derive(Debug, Default)]
pub(crate) struct GpuSubmissionQueue {
    fences: VecDeque<GpuFence>,
    last_submission: u64,
    completed_submission: u64,
}

impl GpuSubmissionQueue {
    pub(crate) fn pending_count(&self) -> usize {
        self.fences.len()
    }

    pub(crate) fn last_submission(&self) -> u64 {
        self.last_submission
    }

    pub(crate) fn completed_submission(&self) -> u64 {
        self.completed_submission
    }

    pub(crate) fn submit(&mut self, gl: &glow::Context) -> Result<u64, String> {
        let submission = self
            .last_submission
            .checked_add(1)
            .ok_or_else(|| String::from("GPU submission overflow"))?;

        let fence = GpuFence::new(gl, submission)?;

        self.fences.push_back(fence);
        self.last_submission = submission;

        Ok(submission)
    }

    pub(crate) fn wait(&self, gl: &glow::Context, submission: u64, timeout: i32) -> GpuFenceStatus {
        if submission <= self.completed_submission {
            return GpuFenceStatus::Signaled;
        }
        self.fences
            .iter()
            .find(|f| f.submission() == submission)
            .map_or(GpuFenceStatus::Failed, |f| f.wait(gl, timeout))
    }
    pub(crate) fn poll(&mut self, gl: &glow::Context) -> Result<u64, String> {
        while let Some(fence) = self.fences.front() {
            match fence.poll(gl) {
                GpuFenceStatus::Pending => break,

                GpuFenceStatus::Failed => {
                    return Err(String::from("GPU fence synchronization failed"));
                }

                GpuFenceStatus::Signaled => {
                    if let Some(mut fence) = self.fences.pop_front() {
                        self.completed_submission = fence.submission();

                        fence.destroy(gl);
                    }
                }
            }
        }

        Ok(self.completed_submission)
    }

    pub(crate) fn finish(&mut self, gl: &glow::Context) {
        unsafe {
            gl.finish();
        }

        while let Some(mut fence) = self.fences.pop_front() {
            fence.destroy(gl);
        }

        self.completed_submission = self.last_submission;
    }
}
