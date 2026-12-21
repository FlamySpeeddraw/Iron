use std::time::Duration;

use super::{ResourceKind, ResourceMetadata, ResourceStatus};

#[derive(Debug, Clone)]
pub struct ResourceLeakEntry {
    pub kind: ResourceKind,
    pub label: Option<String>,
    pub status: ResourceStatus,
    pub estimated_bytes: Option<usize>,
    pub lifetime: Duration,
    pub usage_count: u64,
}

impl From<&ResourceMetadata> for ResourceLeakEntry {
    fn from(metadata: &ResourceMetadata) -> Self {
        Self {
            kind: metadata.kind(),
            label: metadata.label().map(str::to_owned),
            status: metadata.status(),
            estimated_bytes: metadata.estimated_bytes(),
            lifetime: metadata.lifetime(),
            usage_count: metadata.usage_count(),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct ResourceLeakReport {
    entries: Vec<ResourceLeakEntry>,
}

impl ResourceLeakReport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> &[ResourceLeakEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn estimated_bytes(&self) -> usize {
        self.entries
            .iter()
            .filter_map(|entry| entry.estimated_bytes)
            .fold(0, usize::saturating_add)
    }

    pub fn unmeasured_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.estimated_bytes.is_none())
            .count()
    }

    pub fn pending_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.status.is_pending_destruction())
            .count()
    }

    pub fn add(&mut self, metadata: &ResourceMetadata) {
        if metadata.status().is_allocated() {
            self.entries.push(metadata.into());
        }
    }

    pub fn extend<'a>(&mut self, metadata: impl IntoIterator<Item = &'a ResourceMetadata>) {
        for entry in metadata {
            self.add(entry);
        }
    }

    pub fn sort_by_lifetime(&mut self) {
        self.entries
            .sort_by_key(|entry| std::cmp::Reverse(entry.lifetime));
    }
}

impl std::fmt::Display for ResourceLeakReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Remaining resources: {}", self.len(),)?;

        writeln!(f, "Pending destruction: {}", self.pending_count(),)?;

        for entry in &self.entries {
            writeln!(
                f,
                "{} | {} | {:?} | {:.3}s | uses={}",
                entry.kind,
                entry.label.as_deref().unwrap_or("Unnamed"),
                entry.status,
                entry.lifetime.as_secs_f64(),
                entry.usage_count,
            )?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alive_resources_are_reported() {
        let metadata = ResourceMetadata::new(ResourceKind::Texture);

        let mut report = ResourceLeakReport::new();

        report.add(&metadata);

        assert_eq!(report.len(), 1);
    }

    #[test]
    fn destroyed_resources_are_excluded() {
        let mut metadata = ResourceMetadata::new(ResourceKind::Texture);

        metadata.mark_destroyed();

        let mut report = ResourceLeakReport::new();

        report.add(&metadata);

        assert!(report.is_empty());
    }

    #[test]
    fn pending_resources_are_reported() {
        let mut metadata = ResourceMetadata::new(ResourceKind::Texture);

        metadata.mark_pending_destruction();

        let mut report = ResourceLeakReport::new();

        report.add(&metadata);

        assert_eq!(report.pending_count(), 1);
    }

    #[test]
    fn memory_estimates_are_accumulated() {
        let metadata = ResourceMetadata::new(ResourceKind::Texture).with_estimated_bytes(1024);

        let mut report = ResourceLeakReport::new();

        report.add(&metadata);

        assert_eq!(report.estimated_bytes(), 1024);
    }
}
