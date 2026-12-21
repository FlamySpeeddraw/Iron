use crate::{ResourceBudget, ResourceBudgetError};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn reserved_upload_bytes(&self) -> u64 {
        self.renderer.reserved_upload_bytes()
    }

    pub fn resource_budget(&self) -> Option<ResourceBudget> {
        self.renderer.resource_budget()
    }

    pub fn set_resource_budget(&mut self, budget: Option<ResourceBudget>) {
        self.renderer.set_resource_budget(budget);
    }

    pub fn validate_resource_allocation(&self, bytes: u64) -> Result<(), ResourceBudgetError> {
        self.renderer.validate_resource_allocation(bytes)
    }
}
