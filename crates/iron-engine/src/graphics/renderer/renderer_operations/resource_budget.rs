use crate::{ResourceBudget, ResourceBudgetError};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn resource_budget(&self) -> Option<ResourceBudget> {
        self.resource_budget
    }

    pub(crate) fn set_resource_budget(&mut self, budget: Option<ResourceBudget>) {
        self.resource_budget = budget;
    }

    pub(crate) fn reserved_upload_bytes(&self) -> u64 {
        self.upload_reservations
            .values()
            .filter(|(handle, _)| !handle.is_finished())
            .fold(0u64, |sum, (_, size)| sum.saturating_add(*size))
    }

    pub(in super::super) fn check_budget(&self, bytes: u64) -> crate::EngineResult<()> {
        self.validate_resource_allocation(bytes)
            .map_err(crate::EngineError::ResourceBudgetExceeded)
    }

    pub(in super::super) fn check_image_budget(
        &self,
        width: u32,
        height: u32,
        format: crate::TextureFormat,
        mipmaps: bool,
        layers: u64,
    ) -> crate::EngineResult<()> {
        if self.resource_budget.is_none() {
            return Ok(());
        }
        let levels = if mipmaps {
            u32::BITS - width.max(height).leading_zeros()
        } else {
            1
        };
        self.check_budget(
            crate::graphics::resources::image_bytes(
                width,
                height,
                levels,
                format.bytes_per_pixel(),
            )
            .saturating_mul(layers),
        )
    }

    pub(crate) fn validate_resource_allocation(
        &self,
        bytes: u64,
    ) -> Result<(), ResourceBudgetError> {
        let Some(budget) = self.resource_budget else {
            return Ok(());
        };

        let mut statistics = self.resource_statistics();
        statistics.estimated_gpu_bytes = statistics
            .estimated_gpu_bytes
            .saturating_add(self.reserved_upload_bytes());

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
