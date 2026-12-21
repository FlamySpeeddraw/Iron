use super::{ResourceKind, ResourceMetadata, ResourceStatus, ResourceTracker};

#[test]
fn metadata_initialization() {
    let metadata = ResourceMetadata::new(ResourceKind::Texture);

    assert_eq!(metadata.kind(), ResourceKind::Texture);
    assert_eq!(metadata.status(), ResourceStatus::Alive);
    assert_eq!(metadata.usage_count(), 0);
    assert_eq!(metadata.estimated_bytes(), None);
}

#[test]
fn metadata_usage_tracking() {
    let mut metadata = ResourceMetadata::new(ResourceKind::Texture);

    assert!(metadata.mark_used());
    assert!(metadata.mark_used());

    assert_eq!(metadata.usage_count(), 2);
}

#[test]
fn metadata_lifecycle() {
    let mut metadata = ResourceMetadata::new(ResourceKind::Texture);

    assert!(metadata.mark_pending_destruction());
    assert!(!metadata.mark_used());
    assert!(metadata.mark_destroyed());
    assert!(!metadata.mark_destroyed());
    assert!(metadata.destroyed_at().is_some());
}

#[test]
fn tracker_registration() {
    let mut tracker = ResourceTracker::new();

    assert!(tracker.register(1, ResourceMetadata::new(ResourceKind::Texture),));

    assert!(tracker.contains(1));
    assert_eq!(tracker.len(), 1);
}

#[test]
fn tracker_rejects_duplicate_resources() {
    let mut tracker = ResourceTracker::new();

    tracker.register(1, ResourceMetadata::new(ResourceKind::Texture));

    assert!(!tracker.register(1, ResourceMetadata::new(ResourceKind::Shader),));

    assert_eq!(tracker.get(1).unwrap().kind(), ResourceKind::Texture,);
}

#[test]
fn tracker_memory_accounting() {
    let mut tracker = ResourceTracker::new();

    tracker.register(
        1,
        ResourceMetadata::new(ResourceKind::Texture).with_estimated_bytes(1024),
    );

    tracker.register(
        2,
        ResourceMetadata::new(ResourceKind::UniformBuffer).with_estimated_bytes(256),
    );

    assert_eq!(tracker.estimated_bytes(), 1280);

    tracker.mark_pending_destruction(1);

    assert_eq!(tracker.estimated_bytes(), 1280);

    tracker.mark_destroyed(1);

    assert_eq!(tracker.estimated_bytes(), 256);
}

#[test]
fn tracker_resource_counts() {
    let mut tracker = ResourceTracker::new();

    for id in 0..3 {
        tracker.register(id, ResourceMetadata::new(ResourceKind::Texture));
    }

    tracker.mark_pending_destruction(1);
    tracker.mark_destroyed(2);

    assert_eq!(tracker.alive_count(), 1);
    assert_eq!(tracker.pending_count(), 1);
    assert_eq!(tracker.destroyed_count(), 1);
}

#[test]
fn tracker_purges_destroyed_resources() {
    let mut tracker = ResourceTracker::new();

    tracker.register(1, ResourceMetadata::new(ResourceKind::Texture));

    tracker.mark_destroyed(1);

    assert_eq!(tracker.purge_destroyed(), 1);
    assert!(tracker.is_empty());
}

#[test]
fn tracker_filters_resource_kinds() {
    let mut tracker = ResourceTracker::new();

    tracker.register(1, ResourceMetadata::new(ResourceKind::Texture));

    tracker.register(2, ResourceMetadata::new(ResourceKind::Shader));

    assert_eq!(tracker.resources_of_kind(ResourceKind::Texture).count(), 1,);
}
