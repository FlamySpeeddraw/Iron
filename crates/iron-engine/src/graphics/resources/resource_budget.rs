use super::ResourceStatistics;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudget {
    pub limit_bytes: u64,
}

impl ResourceBudget {
    pub const fn new(limit_bytes: u64) -> Self {
        Self { limit_bytes }
    }

    pub fn remaining(self, statistics: ResourceStatistics) -> u64 {
        self.limit_bytes
            .saturating_sub(statistics.estimated_gpu_bytes)
    }

    pub fn is_exceeded(self, statistics: ResourceStatistics) -> bool {
        statistics.estimated_gpu_bytes > self.limit_bytes
    }

    pub fn can_allocate(self, statistics: ResourceStatistics, bytes: u64) -> bool {
        statistics
            .estimated_gpu_bytes
            .checked_add(bytes)
            .is_some_and(|total| total <= self.limit_bytes)
    }

    pub fn utilization(self, statistics: ResourceStatistics) -> f64 {
        if self.limit_bytes == 0 {
            return if statistics.estimated_gpu_bytes == 0 {
                0.0
            } else {
                f64::INFINITY
            };
        }

        statistics.estimated_gpu_bytes as f64 / self.limit_bytes as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn statistics(bytes: u64) -> ResourceStatistics {
        ResourceStatistics {
            estimated_gpu_bytes: bytes,
            ..Default::default()
        }
    }

    #[test]
    fn allocation_within_budget() {
        let budget = ResourceBudget::new(1024);

        assert!(budget.can_allocate(statistics(512), 256));
    }

    #[test]
    fn allocation_at_budget_limit() {
        let budget = ResourceBudget::new(1024);

        assert!(budget.can_allocate(statistics(512), 512));
    }

    #[test]
    fn allocation_exceeding_budget() {
        let budget = ResourceBudget::new(1024);

        assert!(!budget.can_allocate(statistics(512), 513));
    }

    #[test]
    fn allocation_overflow_is_rejected() {
        let budget = ResourceBudget::new(u64::MAX);

        assert!(!budget.can_allocate(statistics(u64::MAX), 1,));
    }
}
