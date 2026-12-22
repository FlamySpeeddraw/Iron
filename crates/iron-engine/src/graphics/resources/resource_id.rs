use core::fmt;
#[cfg(feature = "vulkan")]
use std::sync::atomic::{AtomicU64, Ordering};
use std::{
    hash::{Hash, Hasher},
    marker::PhantomData,
};

#[cfg(feature = "vulkan")]
static NEXT_RENDERER_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RendererId(u64);

#[cfg(feature = "vulkan")]
impl RendererId {
    pub(crate) fn new() -> Self {
        let id = NEXT_RENDERER_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .expect("Renderer ID overflow");

        Self(id)
    }
}

pub struct ResourceId<T> {
    pub(super) owner: RendererId,
    pub(super) index: u64,
    pub(super) generation: u64,
    marker: PhantomData<fn() -> T>,
}

impl<T> ResourceId<T> {
    #[cfg(feature = "vulkan")]
    pub(crate) fn new(owner: RendererId, index: u64, generation: u64) -> Self {
        Self {
            owner,
            index,
            generation,
            marker: PhantomData,
        }
    }

    pub const fn index(self) -> u64 {
        self.index
    }

    pub const fn generation(self) -> u64 {
        self.generation
    }
}

impl<T> Copy for ResourceId<T> {}

impl<T> Clone for ResourceId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for ResourceId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.owner == other.owner
            && self.index == other.index
            && self.generation == other.generation
    }
}

impl<T> Eq for ResourceId<T> {}

impl<T> PartialOrd for ResourceId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for ResourceId<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.owner
            .0
            .cmp(&other.owner.0)
            .then_with(|| self.index.cmp(&other.index))
            .then_with(|| self.generation.cmp(&other.generation))
    }
}

impl<T> Hash for ResourceId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.owner.hash(state);
        self.index.hash(state);
        self.generation.hash(state);
    }
}

impl<T> fmt::Debug for ResourceId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResourceId")
            .field("owner", &self.owner)
            .field("index", &self.index)
            .field("generation", &self.generation)
            .finish()
    }
}
