use crate::{ResourceHandle, ResourceMetadata};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn resource_metadata(&self, resource: ResourceHandle) -> Option<&ResourceMetadata> {
        self.renderer.resource_metadata(resource)
    }

    pub fn mark_resource_used(&mut self, resource: ResourceHandle) -> bool {
        self.renderer.mark_resource_used(resource)
    }
}
