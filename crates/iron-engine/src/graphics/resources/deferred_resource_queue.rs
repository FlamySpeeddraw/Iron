use std::collections::{HashSet, VecDeque};

use super::{DeferredResource, GpuSubmissionQueue};

#[derive(Debug, Default)]
pub(crate) struct DeferredResourceQueue {
    submissions: GpuSubmissionQueue,
    pending: VecDeque<(u64, DeferredResource)>,
    registered: HashSet<DeferredResource>,
}

impl DeferredResourceQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn len(&self) -> usize {
        self.registered.len()
    }

    pub(crate) fn pending_fences(&self) -> usize {
        self.submissions.pending_count()
    }

    pub(crate) fn last_submission(&self) -> u64 {
        self.submissions.last_submission()
    }

    pub(crate) fn completed_submission(&self) -> u64 {
        self.submissions.completed_submission()
    }

    pub(crate) fn contains(&self, resource: DeferredResource) -> bool {
        self.registered.contains(&resource)
    }

    pub(crate) fn signal(&mut self, gl: &glow::Context) -> Result<u64, String> {
        self.submissions.submit(gl)
    }
    pub(crate) fn wait(
        &self,
        gl: &glow::Context,
        submission: u64,
        timeout: i32,
    ) -> super::GpuFenceStatus {
        self.submissions.wait(gl, submission, timeout)
    }
    pub(crate) fn retire(
        &mut self,
        gl: &glow::Context,
        resource: DeferredResource,
    ) -> Result<bool, String> {
        if self.registered.contains(&resource) {
            return Ok(false);
        }

        let submission = self.submissions.submit(gl)?;

        self.registered.insert(resource);
        self.pending.push_back((submission, resource));

        Ok(true)
    }

    pub(crate) fn collect(&mut self, gl: &glow::Context) -> Result<Vec<DeferredResource>, String> {
        let completed = self.submissions.poll(gl)?;

        let mut resources = Vec::new();

        while self
            .pending
            .front()
            .is_some_and(|(submission, _)| *submission <= completed)
        {
            if let Some((_, resource)) = self.pending.pop_front() {
                self.registered.remove(&resource);
                resources.push(resource);
            }
        }

        Ok(resources)
    }

    pub(crate) fn finish(&mut self, gl: &glow::Context) -> Vec<DeferredResource> {
        self.submissions.finish(gl);
        self.registered.clear();

        self.pending
            .drain(..)
            .map(|(_, resource)| resource)
            .collect()
    }
}
