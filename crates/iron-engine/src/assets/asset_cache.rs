use std::{collections::HashMap, hash::Hash};

use crate::{EngineError, EngineResult};

use super::AssetEntry;

pub(crate) struct AssetCache<K, I> {
    entries: HashMap<K, AssetEntry<I>>,
    keys: HashMap<I, K>,
}

impl<K, I> AssetCache<K, I>
where
    K: Clone + Eq + Hash,
    I: Copy + Eq + Hash,
{
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
            keys: HashMap::new(),
        }
    }

    pub(crate) fn acquire(&mut self, key: &K) -> EngineResult<Option<I>> {
        let Some(entry) = self.entries.get_mut(key) else {
            return Ok(None);
        };

        if !entry.retain() {
            return Err(EngineError::AssetReferenceOverflow);
        }

        Ok(Some(entry.id()))
    }

    pub(crate) fn insert(&mut self, key: K, id: I) {
        assert!(!self.entries.contains_key(&key));
        assert!(!self.keys.contains_key(&id));

        self.keys.insert(id, key.clone());
        self.entries.insert(key, AssetEntry::new(id));
    }

    pub(crate) fn contains(&self, id: I) -> bool {
        self.keys.contains_key(&id)
    }

    pub(crate) fn references(&self, id: I) -> Option<usize> {
        let key = self.keys.get(&id)?;

        self.entries.get(key).map(AssetEntry::references)
    }

    pub(crate) fn release(&mut self, id: I) -> EngineResult<bool> {
        let key = self.keys.get(&id).ok_or(EngineError::AssetNotFound)?;

        let entry = self
            .entries
            .get_mut(key)
            .ok_or(EngineError::AssetNotFound)?;

        Ok(!entry.release())
    }

    pub(crate) fn remove(&mut self, id: I) -> bool {
        let Some(key) = self.keys.remove(&id) else {
            return false;
        };

        self.entries.remove(&key).is_some()
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn total_references(&self) -> usize {
        self.entries.values().fold(0_usize, |total, entry| {
            total.saturating_add(entry.references())
        })
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.keys.clear();
    }
}

impl<K, I> Default for AssetCache<K, I>
where
    K: Clone + Eq + Hash,
    I: Copy + Eq + Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_asset() {
        let mut cache = AssetCache::new();

        cache.insert("model", 1_u32);

        assert_eq!(cache.len(), 1);
        assert_eq!(cache.references(1), Some(1));
    }

    #[test]
    fn acquire_existing_asset() {
        let mut cache = AssetCache::new();

        cache.insert("model", 1_u32);

        assert_eq!(cache.acquire(&"model").unwrap(), Some(1),);

        assert_eq!(cache.references(1), Some(2));
    }

    #[test]
    fn acquire_missing_asset() {
        let mut cache = AssetCache::<&str, u32>::new();

        assert_eq!(cache.acquire(&"missing").unwrap(), None,);
    }

    #[test]
    fn release_shared_asset() {
        let mut cache = AssetCache::new();

        cache.insert("model", 1_u32);
        cache.acquire(&"model").unwrap();

        assert!(!cache.release(1).unwrap());
        assert_eq!(cache.references(1), Some(1));
    }

    #[test]
    fn release_last_reference() {
        let mut cache = AssetCache::new();

        cache.insert("model", 1_u32);

        assert!(cache.release(1).unwrap());
        assert_eq!(cache.references(1), Some(1));
    }

    #[test]
    fn remove_asset() {
        let mut cache = AssetCache::new();

        cache.insert("model", 1_u32);

        assert!(cache.remove(1));
        assert!(!cache.contains(1));
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn total_references() {
        let mut cache = AssetCache::new();

        cache.insert("first", 1_u32);
        cache.insert("second", 2_u32);
        cache.acquire(&"first").unwrap();

        assert_eq!(cache.total_references(), 3);
    }

    #[test]
    fn clear_cache() {
        let mut cache = AssetCache::new();

        cache.insert("model", 1_u32);
        cache.clear();

        assert_eq!(cache.len(), 0);
        assert_eq!(cache.total_references(), 0);
        assert!(!cache.contains(1));
    }
}
