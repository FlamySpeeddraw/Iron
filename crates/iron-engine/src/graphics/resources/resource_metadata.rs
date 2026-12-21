use std::time::{Duration, Instant};

use super::{ResourceKind, ResourceStatus};

#[derive(Debug, Clone)]
pub struct ResourceMetadata {
    kind: ResourceKind,
    label: Option<String>,
    status: ResourceStatus,
    estimated_bytes: Option<usize>,
    created_at: Instant,
    last_used_at: Instant,
    usage_count: u64,
    destroyed_at: Option<Instant>,
}

impl ResourceMetadata {
    pub fn new(kind: ResourceKind) -> Self {
        let now = Instant::now();

        Self {
            kind,
            label: None,
            status: ResourceStatus::Alive,
            estimated_bytes: None,
            created_at: now,
            last_used_at: now,
            usage_count: 0,
            destroyed_at: None,
        }
    }

    pub const fn kind(&self) -> ResourceKind {
        self.kind
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub const fn status(&self) -> ResourceStatus {
        self.status
    }

    pub const fn estimated_bytes(&self) -> Option<usize> {
        self.estimated_bytes
    }

    pub const fn created_at(&self) -> Instant {
        self.created_at
    }

    pub const fn last_used_at(&self) -> Instant {
        self.last_used_at
    }

    pub const fn usage_count(&self) -> u64 {
        self.usage_count
    }

    pub const fn destroyed_at(&self) -> Option<Instant> {
        self.destroyed_at
    }

    pub fn lifetime(&self) -> Duration {
        self.destroyed_at
            .unwrap_or_else(Instant::now)
            .saturating_duration_since(self.created_at)
    }

    pub fn idle_time(&self) -> Duration {
        self.destroyed_at
            .unwrap_or_else(Instant::now)
            .saturating_duration_since(self.last_used_at)
    }

    pub fn set_label(&mut self, label: impl Into<String>) {
        self.label = Some(label.into());
    }

    pub fn clear_label(&mut self) {
        self.label = None;
    }

    pub fn set_estimated_bytes(&mut self, bytes: Option<usize>) {
        self.estimated_bytes = bytes;
    }

    pub fn mark_used(&mut self) -> bool {
        if !self.status.is_alive() {
            return false;
        }

        self.last_used_at = Instant::now();
        self.usage_count = self.usage_count.saturating_add(1);

        true
    }

    pub fn mark_pending_destruction(&mut self) -> bool {
        if !self.status.is_alive() {
            return false;
        }

        self.status = ResourceStatus::PendingDestruction;

        true
    }

    pub fn mark_destroyed(&mut self) -> bool {
        if self.status.is_destroyed() {
            return false;
        }

        self.status = ResourceStatus::Destroyed;
        self.destroyed_at = Some(Instant::now());

        true
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.set_label(label);
        self
    }

    pub fn with_estimated_bytes(mut self, bytes: usize) -> Self {
        self.set_estimated_bytes(Some(bytes));
        self
    }

    pub fn cancel_pending_destruction(&mut self) -> bool {
        if !self.status.is_pending_destruction() {
            return false;
        }

        self.status = ResourceStatus::Alive;

        true
    }
}
