use std::{collections::HashMap, hash::Hash};

use super::{ResourceKind, ResourceMetadata};

#[derive(Debug)]
pub struct ResourceTracker<K> {
    resources: HashMap<K, ResourceMetadata>,
}

impl<K> Default for ResourceTracker<K> {
    fn default() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }
}

impl<K> ResourceTracker<K>
where
    K: Copy + Eq + Hash,
{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.resources.len()
    }

    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }

    pub fn contains(&self, id: K) -> bool {
        self.resources.contains_key(&id)
    }

    pub fn register(&mut self, id: K, metadata: ResourceMetadata) -> bool {
        use std::collections::hash_map::Entry;

        match self.resources.entry(id) {
            Entry::Occupied(_) => false,
            Entry::Vacant(entry) => {
                entry.insert(metadata);
                true
            }
        }
    }

    pub fn get(&self, id: K) -> Option<&ResourceMetadata> {
        self.resources.get(&id)
    }

    pub fn get_mut(&mut self, id: K) -> Option<&mut ResourceMetadata> {
        self.resources.get_mut(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (K, &ResourceMetadata)> + '_ {
        self.resources.iter().map(|(id, metadata)| (*id, metadata))
    }

    pub fn resources_of_kind(
        &self,
        kind: ResourceKind,
    ) -> impl Iterator<Item = (K, &ResourceMetadata)> + '_ {
        self.iter()
            .filter(move |(_, metadata)| metadata.kind() == kind)
    }

    pub fn alive_count(&self) -> usize {
        self.resources
            .values()
            .filter(|metadata| metadata.status().is_alive())
            .count()
    }

    pub fn pending_count(&self) -> usize {
        self.resources
            .values()
            .filter(|metadata| metadata.status().is_pending_destruction())
            .count()
    }

    pub fn destroyed_count(&self) -> usize {
        self.resources
            .values()
            .filter(|metadata| metadata.status().is_destroyed())
            .count()
    }

    pub fn estimated_bytes(&self) -> usize {
        self.resources
            .values()
            .filter(|metadata| metadata.status().is_allocated())
            .filter_map(ResourceMetadata::estimated_bytes)
            .fold(0, usize::saturating_add)
    }

    pub fn mark_used(&mut self, id: K) -> bool {
        self.get_mut(id).is_some_and(ResourceMetadata::mark_used)
    }

    pub fn mark_pending_destruction(&mut self, id: K) -> bool {
        self.get_mut(id)
            .is_some_and(ResourceMetadata::mark_pending_destruction)
    }

    pub fn mark_destroyed(&mut self, id: K) -> bool {
        self.get_mut(id)
            .is_some_and(ResourceMetadata::mark_destroyed)
    }

    pub fn remove(&mut self, id: K) -> Option<ResourceMetadata> {
        self.resources.remove(&id)
    }

    pub fn purge_destroyed(&mut self) -> usize {
        let previous_count = self.resources.len();

        self.resources
            .retain(|_, metadata| !metadata.status().is_destroyed());

        previous_count - self.resources.len()
    }

    pub fn clear(&mut self) {
        self.resources.clear();
    }
}
