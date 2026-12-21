use std::collections::VecDeque;

#[derive(Debug)]
struct DeferredEntry<T> {
    resource: T,
    submission: u64,
}

#[derive(Debug)]
pub struct DeferredDestruction<T> {
    entries: VecDeque<DeferredEntry<T>>,
    last_submission: u64,
    completed_submission: u64,
}

impl<T> Default for DeferredDestruction<T> {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            last_submission: 0,
            completed_submission: 0,
        }
    }
}

impl<T> DeferredDestruction<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn last_submission(&self) -> u64 {
        self.last_submission
    }

    pub fn completed_submission(&self) -> u64 {
        self.completed_submission
    }

    pub fn submit(&mut self) -> Option<u64> {
        self.last_submission = self.last_submission.checked_add(1)?;

        Some(self.last_submission)
    }

    pub fn retire(&mut self, resource: T) {
        self.entries.push_back(DeferredEntry {
            resource,
            submission: self.last_submission,
        });
    }

    pub fn complete(&mut self, submission: u64) -> bool {
        if submission > self.last_submission {
            return false;
        }

        self.completed_submission = self.completed_submission.max(submission);

        true
    }

    pub fn collect(&mut self) -> Vec<T> {
        let mut resources = Vec::new();

        while self
            .entries
            .front()
            .is_some_and(|entry| entry.submission <= self.completed_submission)
        {
            if let Some(entry) = self.entries.pop_front() {
                resources.push(entry.resource);
            }
        }

        resources
    }

    pub fn drain(&mut self) -> impl Iterator<Item = T> + '_ {
        self.entries.drain(..).map(|entry| entry.resource)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_resources_are_preserved() {
        let mut queue = DeferredDestruction::new();

        queue.submit().unwrap();
        queue.retire(10);

        assert!(queue.collect().is_empty());
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn completed_resources_are_collected() {
        let mut queue = DeferredDestruction::new();

        let submission = queue.submit().unwrap();

        queue.retire(10);
        queue.retire(20);
        queue.complete(submission);

        assert_eq!(queue.collect(), vec![10, 20]);
        assert!(queue.is_empty());
    }

    #[test]
    fn submissions_are_collected_in_order() {
        let mut queue = DeferredDestruction::new();

        let first = queue.submit().unwrap();
        queue.retire(10);

        let second = queue.submit().unwrap();
        queue.retire(20);

        queue.complete(first);

        assert_eq!(queue.collect(), vec![10]);
        assert_eq!(queue.len(), 1);

        queue.complete(second);

        assert_eq!(queue.collect(), vec![20]);
    }

    #[test]
    fn invalid_submission_is_rejected() {
        let mut queue = DeferredDestruction::<u32>::new();

        assert!(!queue.complete(1));
    }

    #[test]
    fn completion_never_moves_backwards() {
        let mut queue = DeferredDestruction::<u32>::new();

        let first = queue.submit().unwrap();
        let second = queue.submit().unwrap();

        queue.complete(second);
        queue.complete(first);

        assert_eq!(queue.completed_submission(), second);
    }

    #[test]
    fn drain_returns_all_resources() {
        let mut queue = DeferredDestruction::new();

        queue.submit().unwrap();
        queue.retire(10);
        queue.retire(20);

        assert_eq!(queue.drain().collect::<Vec<_>>(), vec![10, 20],);

        assert!(queue.is_empty());
    }
}
