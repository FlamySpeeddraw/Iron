use super::{BackendResult, Device};
use crate::backend::OcclusionResult;
use ash::vk;
use std::rc::Rc;

pub(super) struct Query {
    device: Rc<Device>,
    pub pool: vk::QueryPool,
    pending: Option<(u64, u32)>,
    ready: Option<OcclusionResult>,
}

impl Query {
    pub fn new(device: Rc<Device>) -> BackendResult<Self> {
        let info = vk::QueryPoolCreateInfo::default()
            .query_type(vk::QueryType::OCCLUSION)
            .query_count(1);
        let pool = unsafe { device.raw.create_query_pool(&info, None) }?;
        Ok(Self {
            device,
            pool,
            pending: None,
            ready: None,
        })
    }

    pub fn submitted(&mut self, submission: u64, instance: u32) {
        self.pending = Some((submission, instance));
    }

    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn resolve(&mut self) -> BackendResult<()> {
        let Some((submission, instance)) = self.pending else {
            return Ok(());
        };
        let mut samples = [0u64];
        unsafe {
            self.device.raw.get_query_pool_results(
                self.pool,
                0,
                &mut samples,
                vk::QueryResultFlags::TYPE_64,
            )
        }?;
        self.ready = Some(OcclusionResult {
            submission,
            instance,
            passed: samples[0] != 0,
        });
        self.pending = None;
        Ok(())
    }

    pub fn take(&mut self) -> Option<OcclusionResult> {
        self.ready.take()
    }
}

impl Drop for Query {
    fn drop(&mut self) {
        unsafe { self.device.raw.destroy_query_pool(self.pool, None) };
    }
}
