use super::{RenderResourceDescriptor, RenderResourceId};

#[derive(Debug, Clone, PartialEq)]
pub struct RenderResourceAllocation {
    slot: usize,
    descriptor: RenderResourceDescriptor,
    resources: Vec<RenderResourceId>,
}

impl RenderResourceAllocation {
    pub(crate) fn new(
        slot: usize,
        descriptor: RenderResourceDescriptor,
        resource: RenderResourceId,
    ) -> Self {
        Self {
            slot,
            descriptor,
            resources: vec![resource],
        }
    }

    pub const fn slot(&self) -> usize {
        self.slot
    }

    pub const fn descriptor(&self) -> RenderResourceDescriptor {
        self.descriptor
    }

    pub fn resources(&self) -> &[RenderResourceId] {
        &self.resources
    }

    pub fn resource_count(&self) -> usize {
        self.resources.len()
    }

    pub fn is_aliased(&self) -> bool {
        self.resources.len() > 1
    }

    pub fn contains(&self, resource: RenderResourceId) -> bool {
        self.resources.contains(&resource)
    }

    pub(crate) fn add_resource(&mut self, resource: RenderResourceId) {
        self.resources.push(resource);
    }
}
