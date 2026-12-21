use super::{PipelineDescriptor, PipelineId, PipelineResource};
use crate::{
    ShaderId,
    graphics::resources::{RendererId, ResourceKind, ResourceStorage},
};
use std::collections::HashMap;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PipelineCacheStatistics {
    pub entries: usize,
    pub hits: u64,
    pub misses: u64,
    pub bindings: u64,
    pub skipped_bindings: u64,
    pub invalidations: u64,
}

pub(crate) struct PipelineCache {
    descriptors: ResourceStorage<PipelineDescriptor, PipelineResource>,
    ids: HashMap<PipelineDescriptor, PipelineId>,
    active: Option<PipelineId>,
    statistics: PipelineCacheStatistics,
}

impl PipelineCache {
    pub(crate) fn new(owner: RendererId) -> Self {
        Self {
            descriptors: ResourceStorage::new(owner, ResourceKind::Pipeline),
            ids: HashMap::new(),
            active: None,
            statistics: PipelineCacheStatistics::default(),
        }
    }

    pub(crate) fn statistics(&self) -> PipelineCacheStatistics {
        PipelineCacheStatistics {
            entries: self.ids.len(),
            ..self.statistics
        }
    }

    pub(crate) fn descriptor(&self, id: PipelineId) -> Option<PipelineDescriptor> {
        self.descriptors.get(id).copied()
    }

    pub(crate) fn active(&self) -> Option<PipelineId> {
        self.active
    }

    pub(crate) fn resolve(&mut self, descriptor: PipelineDescriptor) -> PipelineId {
        if let Some(&id) = self.ids.get(&descriptor) {
            self.statistics.hits = self.statistics.hits.saturating_add(1);
            return id;
        }
        let id = self.descriptors.insert(descriptor);
        self.ids.insert(descriptor, id);
        self.statistics.misses = self.statistics.misses.saturating_add(1);
        id
    }

    pub(crate) fn skip_binding(&mut self) {
        self.statistics.skipped_bindings = self.statistics.skipped_bindings.saturating_add(1);
    }

    pub(crate) fn mark_bound(&mut self, id: PipelineId) {
        self.active = Some(id);
        self.statistics.bindings = self.statistics.bindings.saturating_add(1);
    }

    pub(crate) fn forget_binding(&mut self) {
        self.active = None;
    }

    pub(crate) fn invalidate(&mut self, id: PipelineId) -> bool {
        let Some(descriptor) = self.descriptors.remove(id) else {
            return false;
        };
        self.ids.remove(&descriptor);
        if self.active == Some(id) {
            self.forget_binding();
        }
        self.statistics.invalidations = self.statistics.invalidations.saturating_add(1);
        true
    }

    pub(crate) fn invalidate_shader(&mut self, shader: ShaderId) {
        self.ids.retain(|descriptor, id| {
            if descriptor.shader != shader {
                return true;
            }
            self.descriptors.remove(*id);
            if self.active == Some(*id) {
                self.active = None;
            }
            self.statistics.invalidations = self.statistics.invalidations.saturating_add(1);
            false
        });
    }

    pub(crate) fn clear(&mut self) {
        for (_, id) in self.ids.drain() {
            self.descriptors.remove(id);
        }
        self.active = None;
        self.statistics = PipelineCacheStatistics::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlendMode, RenderState, graphics::shaders::ShaderResource};

    fn fixture() -> (PipelineCache, PipelineDescriptor, PipelineDescriptor) {
        let owner = RendererId::new();
        let mut shaders = ResourceStorage::<(), ShaderResource>::new(owner, ResourceKind::Shader);
        let mut next = || PipelineDescriptor::new(shaders.insert(()), RenderState::default());
        (PipelineCache::new(owner), next(), next())
    }

    #[test]
    fn reuses_exact_descriptors_and_invalidates_only_dependent_entries() {
        let (mut cache, first, second) = fixture();
        let id = cache.resolve(first);
        assert_eq!(cache.resolve(first), id);
        let mut alpha = first;
        alpha.render_state.blend_mode = BlendMode::Alpha;
        let blended = cache.resolve(alpha);
        let other = cache.resolve(second);
        assert_ne!(id, blended);
        cache.mark_bound(other);
        cache.invalidate_shader(first.shader);
        assert!(cache.descriptor(id).is_none());
        assert!(cache.descriptor(blended).is_none());
        assert_eq!(cache.active(), Some(other));
        assert_eq!(cache.descriptor(other), Some(second));
        assert_eq!(cache.statistics().invalidations, 2);
        assert_eq!(cache.statistics().entries, 1);
        assert_eq!(cache.statistics().hits, 1);
        assert_eq!(cache.statistics().misses, 3);
        cache.invalidate_shader(second.shader);
        assert!(cache.active().is_none());
    }

    #[test]
    fn stale_and_foreign_handles_cannot_alias_a_live_pipeline() {
        let (mut cache, descriptor, _) = fixture();
        let (mut foreign, other, _) = fixture();
        let old = cache.resolve(descriptor);
        let foreign_id = foreign.resolve(other);
        assert!(!cache.invalidate(foreign_id));
        assert!(cache.descriptor(foreign_id).is_none());
        cache.mark_bound(old);
        assert!(cache.invalidate(old));
        assert!(cache.active().is_none());
        let next = cache.resolve(descriptor);
        assert_eq!(old.index(), next.index());
        assert_ne!(old.generation(), next.generation());
        assert!(!cache.invalidate(old));
        cache.mark_bound(next);
        cache.clear();
        assert_eq!(cache.statistics(), PipelineCacheStatistics::default());
        assert!(cache.active().is_none());
        assert_ne!(cache.resolve(descriptor), next);
        assert!(cache.descriptor(next).is_none());
    }
}
