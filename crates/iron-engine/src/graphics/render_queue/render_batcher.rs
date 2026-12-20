use super::{RenderBatch, RenderQueue};

#[derive(Debug, Default)]
pub struct RenderBatcher {
    batches: Vec<RenderBatch>,
}

impl RenderBatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            batches: Vec::with_capacity(capacity),
        }
    }

    pub fn batches(&self) -> &[RenderBatch] {
        &self.batches
    }

    pub fn len(&self) -> usize {
        self.batches.len()
    }

    pub fn is_empty(&self) -> bool {
        self.batches.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.batches.capacity()
    }

    pub fn clear(&mut self) {
        self.batches.clear();
    }

    pub fn command_count(&self) -> usize {
        self.batches.iter().map(RenderBatch::count).sum()
    }

    pub fn single_batch_count(&self) -> usize {
        self.batches
            .iter()
            .filter(|batch| batch.is_single())
            .count()
    }

    pub fn instancing_candidate_count(&self) -> usize {
        self.batches
            .iter()
            .filter(|batch| batch.is_instancing_candidate())
            .count()
    }

    pub fn potential_draw_calls_saved(&self) -> usize {
        self.command_count().saturating_sub(self.len())
    }

    pub fn build(&mut self, queue: &RenderQueue) {
        self.clear();

        let commands = queue.commands();

        if commands.is_empty() {
            return;
        }

        let mut start = 0;

        for index in 1..commands.len() {
            if !commands[start].is_batch_compatible(&commands[index]) {
                self.batches.push(RenderBatch::new(start, index - start));

                start = index;
            }
        }

        self.batches
            .push(RenderBatch::new(start, commands.len() - start));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_queue() {
        let queue = RenderQueue::new();
        let mut batcher = RenderBatcher::new();

        batcher.build(&queue);

        assert!(batcher.is_empty());
        assert_eq!(batcher.command_count(), 0);
        assert_eq!(batcher.potential_draw_calls_saved(), 0);
    }

    #[test]
    fn clear_preserves_capacity() {
        let mut batcher = RenderBatcher::with_capacity(128);
        let capacity = batcher.capacity();

        batcher.clear();

        assert_eq!(batcher.capacity(), capacity);
    }
}
