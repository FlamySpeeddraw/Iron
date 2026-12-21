use super::staging_pool::SLOTS;
use std::collections::VecDeque;

pub(super) struct StagingRing<T> {
    pending: VecDeque<T>,
    next: usize,
}
impl<T> StagingRing<T> {
    pub fn new() -> Self {
        Self {
            pending: VecDeque::with_capacity(SLOTS),
            next: 0,
        }
    }
    pub fn next_slot(&self) -> Option<usize> {
        (self.len() < SLOTS).then_some(self.next)
    }
    pub fn push(&mut self, item: T) {
        assert!(self.len() < SLOTS);
        self.pending.push_back(item);
        self.next = (self.next + 1) % SLOTS;
    }
    pub fn len(&self) -> usize {
        self.pending.len()
    }
    pub fn front(&self) -> Option<&T> {
        self.pending.front()
    }
    pub fn pop(&mut self) -> Option<T> {
        self.pending.pop_front()
    }
}
