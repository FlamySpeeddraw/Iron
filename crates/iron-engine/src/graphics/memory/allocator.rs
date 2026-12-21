use super::{AllocationStrategy, GpuHeapStatistics};
use crate::{EngineError, EngineResult};
use std::ops::Range;

pub(super) struct RangeAllocator {
    free: Vec<Range<usize>>,
    capacity: usize,
    allocated: usize,
    peak: usize,
    count: usize,
    strategy: AllocationStrategy,
}

impl RangeAllocator {
    pub(super) fn new(capacity: usize, strategy: AllocationStrategy) -> Self {
        Self {
            free: std::iter::once(0..capacity).collect(),
            capacity,
            allocated: 0,
            peak: 0,
            count: 0,
            strategy,
        }
    }

    pub(super) fn statistics(&self) -> GpuHeapStatistics {
        GpuHeapStatistics {
            capacity: self.capacity,
            allocated_bytes: self.allocated,
            free_bytes: self.capacity - self.allocated,
            largest_free_block: self.free.iter().map(|range| range.len()).max().unwrap_or(0),
            free_blocks: self.free.len(),
            allocations: self.count,
            peak_allocated_bytes: self.peak,
        }
    }

    pub(super) fn allocate(&mut self, size: usize, alignment: usize) -> EngineResult<usize> {
        if size == 0 || alignment == 0 {
            return Err(EngineError::InvalidGpuAllocation { size, alignment });
        }
        let mut candidates = self.free.iter().enumerate().filter_map(|(index, range)| {
            let offset = range.start.checked_next_multiple_of(alignment)?;
            let end = offset.checked_add(size)?;
            (end <= range.end).then_some((index, offset, end, range.len()))
        });
        let (index, offset, end, _) = match self.strategy {
            AllocationStrategy::FirstFit => candidates.next(),
            AllocationStrategy::BestFit => candidates.min_by_key(|candidate| candidate.3),
        }
        .ok_or(EngineError::GpuHeapExhausted { size, alignment })?;
        let range = self.free[index].clone();
        match (range.start < offset, end < range.end) {
            (true, true) => {
                self.free[index].end = offset;
                self.free.insert(index + 1, end..range.end);
            }
            (true, false) => self.free[index].end = offset,
            (false, true) => self.free[index].start = end,
            (false, false) => {
                self.free.remove(index);
            }
        }
        self.allocated += size;
        self.peak = self.peak.max(self.allocated);
        self.count += 1;
        Ok(offset)
    }

    pub(super) fn release(&mut self, offset: usize, size: usize) {
        let index = self.free.partition_point(|range| range.start < offset);
        let end = offset + size;
        debug_assert!(index == 0 || self.free[index - 1].end <= offset);
        debug_assert!(index == self.free.len() || end <= self.free[index].start);
        let left = index > 0 && self.free[index - 1].end == offset;
        let right = index < self.free.len() && self.free[index].start == end;
        match (left, right) {
            (true, true) => {
                let next = self.free.remove(index);
                self.free[index - 1].end = next.end;
            }
            (true, false) => self.free[index - 1].end = end,
            (false, true) => self.free[index].start = offset,
            (false, false) => self.free.insert(index, offset..end),
        }
        self.allocated -= size;
        self.count -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_remains_reusable_and_merges_on_both_sides() {
        let mut a = RangeAllocator::new(64, AllocationStrategy::FirstFit);
        assert_eq!(a.allocate(3, 1).unwrap(), 0);
        assert_eq!(a.allocate(8, 16).unwrap(), 16);
        assert_eq!(a.allocate(13, 1).unwrap(), 3);
        assert_eq!(a.allocate(40, 1).unwrap(), 24);
        assert_eq!(a.statistics().fragmentation(), 0.0);
        a.release(0, 3);
        a.release(16, 8);
        let stats = a.statistics();
        assert_eq!(stats.largest_free_block, 8);
        assert_eq!(stats.free_bytes, 11);
        assert!(stats.fragmentation() > 0.0);
        assert!(matches!(
            a.allocate(10, 1),
            Err(EngineError::GpuHeapExhausted { .. })
        ));
        assert_eq!(stats, a.statistics());
        a.release(3, 13);
        a.release(24, 40);
        assert_eq!(a.statistics().free_blocks, 1);
        assert_eq!(a.statistics().peak_allocated_bytes, 64);
        assert_eq!(a.allocate(64, 1).unwrap(), 0);
    }

    #[test]
    fn strategies_select_different_holes() {
        for (strategy, expected) in [
            (AllocationStrategy::FirstFit, 0),
            (AllocationStrategy::BestFit, 40),
        ] {
            let mut a = RangeAllocator::new(64, strategy);
            for size in [32, 8, 16, 8] {
                a.allocate(size, 1).unwrap();
            }
            a.release(0, 32);
            a.release(40, 16);
            assert_eq!(a.allocate(12, 4).unwrap(), expected);
        }
    }

    #[test]
    fn invalid_requests_do_not_mutate_free_ranges() {
        let mut a = RangeAllocator::new(32, AllocationStrategy::BestFit);
        a.allocate(1, 1).unwrap();
        let stats = a.statistics();
        for (size, alignment) in [(0, 1), (4, 0), (usize::MAX, 1), (4, usize::MAX)] {
            assert!(a.allocate(size, alignment).is_err());
            assert_eq!(a.statistics(), stats);
        }
    }

    #[test]
    fn mixed_lifetimes_keep_allocations_disjoint() {
        for strategy in [AllocationStrategy::FirstFit, AllocationStrategy::BestFit] {
            let mut a = RangeAllocator::new(1024, strategy);
            let mut live: Vec<(usize, usize)> = Vec::new();
            for i in 1..2000 {
                let size = 1 + i * 13 % 61;
                let align = 1 + i * 17 % 32;
                if i % 3 != 0
                    && let Ok(offset) = a.allocate(size, align)
                {
                    assert_eq!(offset % align, 0);
                    assert!(offset + size <= 1024);
                    assert!(
                        live.iter()
                            .all(|&(other, len)| other + len <= offset || offset + size <= other)
                    );
                    live.push((offset, size));
                } else if !live.is_empty() {
                    let (offset, size) = live.swap_remove(i % live.len());
                    a.release(offset, size);
                }
                let stats = a.statistics();
                assert_eq!(stats.allocations, live.len());
                assert_eq!(
                    stats.free_bytes + live.iter().map(|a| a.1).sum::<usize>(),
                    1024
                );
                assert!(a.free.windows(2).all(|pair| pair[0].end < pair[1].start));
            }
            for (offset, size) in live {
                a.release(offset, size);
            }
            assert_eq!(a.statistics().largest_free_block, 1024);
        }
    }
}
