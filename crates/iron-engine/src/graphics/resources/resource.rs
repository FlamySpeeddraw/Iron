use core::fmt;
use std::{
    hash::{Hash, Hasher},
    marker::PhantomData,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{ResourceKind, ResourceMetadata, resource_slot::ResourceSlot};

static NEXT_RENDERER_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RendererId(u64);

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
    owner: RendererId,
    index: u64,
    generation: u64,
    marker: PhantomData<fn() -> T>,
}

impl<T> ResourceId<T> {
    fn new(owner: RendererId, index: u64, generation: u64) -> Self {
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

pub(crate) struct ResourceStorage<T, K> {
    owner: RendererId,
    kind: ResourceKind,
    slots: Vec<ResourceSlot<T>>,
    free: Vec<usize>,
    marker: PhantomData<fn() -> K>,
}

impl<T, K> ResourceStorage<T, K> {
    pub(crate) fn new(owner: RendererId, kind: ResourceKind) -> Self {
        Self {
            owner,
            kind,
            slots: Vec::new(),
            free: Vec::new(),
            marker: PhantomData,
        }
    }

    pub(crate) fn insert(&mut self, resource: T) -> ResourceId<K> {
        let metadata = ResourceMetadata::new(self.kind);

        let index = if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index];

            slot.value = Some(resource);
            slot.metadata = Some(metadata);

            index
        } else {
            let index = self.slots.len();

            self.slots.push(ResourceSlot::new(resource, metadata));

            index
        };

        ResourceId::new(self.owner, index as u64, self.slots[index].generation)
    }

    fn slot(&self, id: ResourceId<K>) -> Option<&ResourceSlot<T>> {
        if id.owner != self.owner {
            return None;
        }

        let index = usize::try_from(id.index).ok()?;
        let slot = self.slots.get(index)?;

        if slot.generation != id.generation || slot.value.is_none() {
            return None;
        }

        Some(slot)
    }

    fn slot_mut(&mut self, id: ResourceId<K>) -> Option<&mut ResourceSlot<T>> {
        if id.owner != self.owner {
            return None;
        }

        let index = usize::try_from(id.index).ok()?;
        let slot = self.slots.get_mut(index)?;

        if slot.generation != id.generation || slot.value.is_none() {
            return None;
        }

        Some(slot)
    }

    pub(crate) fn get(&self, id: ResourceId<K>) -> Option<&T> {
        self.slot(id)?.value.as_ref()
    }

    pub(crate) fn get_mut(&mut self, id: ResourceId<K>) -> Option<&mut T> {
        self.slot_mut(id)?.value.as_mut()
    }

    pub(crate) fn metadata(&self, id: ResourceId<K>) -> Option<&ResourceMetadata> {
        self.slot(id)?.metadata.as_ref()
    }

    pub(crate) fn metadata_mut(&mut self, id: ResourceId<K>) -> Option<&mut ResourceMetadata> {
        self.slot_mut(id)?.metadata.as_mut()
    }

    pub(crate) fn remove(&mut self, id: ResourceId<K>) -> Option<T> {
        let index = usize::try_from(id.index).ok()?;
        let slot = self.slot_mut(id)?;
        let value = slot.value.take()?;

        slot.metadata = None;

        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(index);
        }

        Some(value)
    }

    pub(crate) fn set_label(&mut self, id: ResourceId<K>, label: String) -> bool {
        let Some(metadata) = self.metadata_mut(id) else {
            return false;
        };

        metadata.set_label(label);

        true
    }

    pub(crate) fn label(&self, id: ResourceId<K>) -> Option<&str> {
        self.metadata(id)?.label()
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().filter_map(|slot| slot.value.as_ref())
    }

    pub(crate) fn metadata_entries(&self) -> impl Iterator<Item = &ResourceMetadata> {
        self.slots.iter().filter_map(|slot| slot.metadata.as_ref())
    }

    pub(crate) fn drain(&mut self) -> impl Iterator<Item = T> + '_ {
        let mut values = Vec::new();

        for (index, slot) in self.slots.iter_mut().enumerate() {
            if let Some(value) = slot.value.take() {
                values.push(value);

                slot.metadata = None;

                if let Some(next) = slot.generation.checked_add(1) {
                    slot.generation = next;
                    self.free.push(index);
                }
            }
        }

        values.into_iter()
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (ResourceId<K>, &mut T)> + '_ {
        let owner = self.owner;

        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, slot)| {
                let id = ResourceId::new(owner, index as u64, slot.generation);

                slot.value.as_mut().map(|value| (id, value))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    enum TestResource {}

    fn storage() -> ResourceStorage<i32, TestResource> {
        ResourceStorage::new(RendererId::new(), ResourceKind::Texture)
    }

    #[test]
    fn insert_and_get_resource() {
        let mut storage = storage();
        let id = storage.insert(42);

        assert_eq!(storage.get(id), Some(&42));
    }

    #[test]
    fn remove_resource() {
        let mut storage = storage();
        let id = storage.insert(42);

        assert_eq!(storage.remove(id), Some(42));
        assert_eq!(storage.get(id), None);
        assert!(storage.metadata(id).is_none());
    }

    #[test]
    fn reject_foreign_resource() {
        let mut first = storage();
        let mut second = storage();

        let first_id = first.insert(10);
        let second_id = second.insert(20);

        assert_ne!(first_id, second_id);
        assert_eq!(second.get(first_id), None);
        assert_eq!(second.remove(first_id), None);
        assert_eq!(second.get(second_id), Some(&20));
        assert!(second.metadata(first_id).is_none());
    }

    #[test]
    fn deleted_ids_are_not_reused() {
        let mut storage = storage();

        let first = storage.insert(10);

        storage.remove(first);

        let second = storage.insert(20);

        assert_ne!(first, second);
        assert_eq!(first.index(), second.index());
        assert_ne!(first.generation(), second.generation());
        assert_eq!(storage.get(first), None);
    }

    #[test]
    fn mutate_resource() {
        let mut storage = storage();
        let id = storage.insert(10);

        *storage.get_mut(id).unwrap() = 42;

        assert_eq!(storage.get(id), Some(&42));
    }

    #[test]
    fn reject_foreign_mutable_resource() {
        let mut first = storage();
        let mut second = storage();

        let id = first.insert(10);

        assert!(second.get_mut(id).is_none());
    }

    #[test]
    fn metadata_is_created_automatically() {
        let mut storage = storage();
        let id = storage.insert(10);

        let metadata = storage.metadata(id).unwrap();

        assert_eq!(metadata.kind(), ResourceKind::Texture);
        assert!(metadata.status().is_alive());
    }

    #[test]
    fn recycled_slots_reset_metadata() {
        let mut storage = storage();

        let first = storage.insert(10);

        storage.set_label(first, String::from("Old Texture"));
        storage.remove(first);

        let second = storage.insert(20);

        assert_eq!(storage.label(second), None);
        assert!(storage.metadata(first).is_none());
    }

    #[test]
    fn drain_invalidates_metadata() {
        let mut storage = storage();

        let first = storage.insert(10);
        let second = storage.insert(20);

        assert_eq!(storage.drain().count(), 2);

        assert!(storage.metadata(first).is_none());
        assert!(storage.metadata(second).is_none());
        assert_eq!(storage.metadata_entries().count(), 0);
    }
}
