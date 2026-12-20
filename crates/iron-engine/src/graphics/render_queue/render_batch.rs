use std::ops::Range;

use super::{RenderCommand, RenderQueue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderBatch {
    start: usize,
    count: usize,
}

impl RenderBatch {
    pub(crate) const fn new(start: usize, count: usize) -> Self {
        Self { start, count }
    }

    pub const fn start(&self) -> usize {
        self.start
    }

    pub const fn count(&self) -> usize {
        self.count
    }

    pub const fn end(&self) -> usize {
        self.start + self.count
    }

    pub const fn range(&self) -> Range<usize> {
        self.start..self.end()
    }

    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub const fn is_single(&self) -> bool {
        self.count == 1
    }

    pub const fn is_instancing_candidate(&self) -> bool {
        self.count > 1
    }

    pub fn commands<'a>(&self, queue: &'a RenderQueue) -> Option<&'a [RenderCommand]> {
        queue.commands().get(self.range())
    }

    pub fn first<'a>(&self, queue: &'a RenderQueue) -> Option<&'a RenderCommand> {
        self.commands(queue)?.first()
    }

    pub fn is_compatible(&self, queue: &RenderQueue) -> bool {
        let Some(commands) = self.commands(queue) else {
            return false;
        };

        let Some(first) = commands.first() else {
            return false;
        };

        commands
            .iter()
            .skip(1)
            .all(|command| first.is_batch_compatible(command))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_range() {
        let batch = RenderBatch::new(5, 10);

        assert_eq!(batch.start(), 5);
        assert_eq!(batch.count(), 10);
        assert_eq!(batch.end(), 15);
        assert_eq!(batch.range(), 5..15);
    }

    #[test]
    fn single_batch() {
        let batch = RenderBatch::new(0, 1);

        assert!(batch.is_single());
        assert!(!batch.is_instancing_candidate());
    }

    #[test]
    fn multiple_instances() {
        let batch = RenderBatch::new(0, 100);

        assert!(batch.is_instancing_candidate());
        assert!(!batch.is_single());
    }
}
