use crate::{ResourceBudget, ResourceBudgetError};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn resource_budget(&self) -> Option<ResourceBudget> {
        self.resource_budget
    }

    pub(crate) fn set_resource_budget(&mut self, budget: Option<ResourceBudget>) {
        self.resource_budget = budget;
    }

    pub(crate) fn validate_resource_allocation(
        &self,
        bytes: u64,
    ) -> Result<(), ResourceBudgetError> {
        let Some(budget) = self.resource_budget else {
            return Ok(());
        };

        let statistics = self.resource_statistics();

        if budget.can_allocate(statistics, bytes) {
            return Ok(());
        }

        Err(ResourceBudgetError {
            limit_bytes: budget.limit_bytes,
            allocated_bytes: statistics.estimated_gpu_bytes,
            requested_bytes: bytes,
        })
    }
}
