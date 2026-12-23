use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SCENE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SceneId(u64);

impl SceneId {
    pub(crate) fn new() -> Self {
        Self(
            NEXT_SCENE_ID
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
                .expect("Scene identifier overflow"),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId {
    scene: SceneId,
    index: u64,
}

impl EntityId {
    pub(crate) const fn new(scene: SceneId, index: u64) -> Self {
        Self { scene, index }
    }

    pub(crate) const fn belongs_to(self, scene: SceneId) -> bool {
        self.scene.0 == scene.0
    }

    pub(super) fn scene_index(self) -> u64 {
        self.scene.0
    }
    pub const fn index(self) -> u64 {
        self.index
    }
}
