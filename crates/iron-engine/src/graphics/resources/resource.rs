use core::fmt;
use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    marker::PhantomData,
    sync::atomic::{AtomicU64, Ordering},
};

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
    marker: PhantomData<fn() -> T>,
}

impl<T> ResourceId<T> {
    fn new(owner: RendererId, index: u64) -> Self {
        Self {
            owner,
            index,
            marker: PhantomData,
        }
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
        self.owner == other.owner && self.index == other.index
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
    }
}

impl<T> Hash for ResourceId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.owner.hash(state);
        self.index.hash(state);
    }
}

impl<T> fmt::Debug for ResourceId<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceId")
            .field("owner", &self.owner)
            .field("index", &self.index)
            .finish()
    }
}

pub(crate) struct ResourceStorage<T, K> {
    owner: RendererId,
    resources: HashMap<u64, T>,
    next_id: u64,
    marker: PhantomData<fn() -> K>,
}

impl<T, K> ResourceStorage<T, K> {
    pub(crate) fn new(owner: RendererId) -> Self {
        Self {
            owner,
            resources: HashMap::new(),
            next_id: 0,
            marker: PhantomData,
        }
    }

    pub(crate) fn insert(&mut self, resource: T) -> ResourceId<K> {
        let index = self.next_id;

        self.next_id = self.next_id.checked_add(1).expect("Resource ID overflow");
        self.resources.insert(index, resource);

        ResourceId::new(self.owner, index)
    }

    pub(crate) fn get(&self, id: ResourceId<K>) -> Option<&T> {
        if id.owner != self.owner {
            return None;
        }

        self.resources.get(&id.index)
    }

    pub(crate) fn get_mut(&mut self, id: ResourceId<K>) -> Option<&mut T> {
        if id.owner != self.owner {
            return None;
        }

        self.resources.get_mut(&id.index)
    }

    pub(crate) fn remove(&mut self, id: ResourceId<K>) -> Option<T> {
        if id.owner != self.owner {
            return None;
        }

        self.resources.remove(&id.index)
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &T> {
        self.resources.values()
    }

    pub(crate) fn drain(&mut self) -> impl Iterator<Item = T> + '_ {
        self.resources.drain().map(|(_, resource)| resource)
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (ResourceId<K>, &mut T)> + '_ {
        let owner = self.owner;

        self.resources
            .iter_mut()
            .map(move |(&index, resource)| (ResourceId::new(owner, index), resource))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    enum TestResource {}

    #[test]
    fn insert_and_get_resource() {
        let mut storage = ResourceStorage::<i32, TestResource>::new(RendererId::new());
        let id = storage.insert(42);

        assert_eq!(storage.get(id), Some(&42));
    }

    #[test]
    fn remove_resource() {
        let mut storage = ResourceStorage::<i32, TestResource>::new(RendererId::new());
        let id = storage.insert(42);

        assert_eq!(storage.remove(id), Some(42));
        assert_eq!(storage.get(id), None);
    }

    #[test]
    fn reject_foreign_resource() {
        let mut first = ResourceStorage::<i32, TestResource>::new(RendererId::new());
        let mut second = ResourceStorage::<i32, TestResource>::new(RendererId::new());

        let first_id = first.insert(10);
        let second_id = second.insert(20);

        assert_ne!(first_id, second_id);
        assert_eq!(second.get(first_id), None);
        assert_eq!(second.remove(first_id), None);
        assert_eq!(second.get(second_id), Some(&20));
    }

    #[test]
    fn deleted_ids_are_not_reused() {
        let mut storage = ResourceStorage::<i32, TestResource>::new(RendererId::new());
        let first = storage.insert(10);

        storage.remove(first);

        let second = storage.insert(20);

        assert_ne!(first, second);
        assert_eq!(storage.get(first), None);
    }

    #[test]
    fn mutate_resource() {
        let mut storage = ResourceStorage::<i32, TestResource>::new(RendererId::new());

        let id = storage.insert(10);

        *storage.get_mut(id).unwrap() = 42;

        assert_eq!(storage.get(id), Some(&42));
    }

    #[test]
    fn reject_foreign_mutable_resource() {
        let mut first = ResourceStorage::<i32, TestResource>::new(RendererId::new());

        let mut second = ResourceStorage::<i32, TestResource>::new(RendererId::new());

        let id = first.insert(10);

        assert!(second.get_mut(id).is_none());
    }
}
