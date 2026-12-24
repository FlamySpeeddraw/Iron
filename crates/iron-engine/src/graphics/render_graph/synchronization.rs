use super::{CompiledRenderGraph, RenderGraph, RenderPassKind, RenderResourceKind};
use crate::{ResourceBarrier, ResourceState};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Storage {
    Slot(usize),
    External(super::RenderResourceId),
}

pub(super) fn state(kind: RenderResourceKind, pass: RenderPassKind, write: bool) -> ResourceState {
    use ResourceState::*;
    if pass.is_transfer() {
        return match (kind.is_buffer(), write) {
            (true, true) => BufferCopyWrite,
            (true, false) => BufferCopyRead,
            (false, true) => TextureCopyWrite,
            (false, false) => TextureCopyRead,
        };
    }
    match kind {
        RenderResourceKind::UniformBuffer => {
            if write {
                BufferCopyWrite
            } else {
                UniformRead
            }
        }
        RenderResourceKind::ShaderStorageBuffer => {
            if write {
                StorageWrite
            } else {
                StorageRead
            }
        }
        RenderResourceKind::RenderTarget if write && pass.is_graphics() => RenderTarget,
        _ if write => ImageWrite,
        _ if pass.is_present() => Present,
        _ => TextureRead,
    }
}
impl CompiledRenderGraph {
    pub fn pass_barriers(&self, index: usize) -> Option<&[ResourceBarrier]> {
        self.transitions.get(index).map(Vec::as_slice)
    }
    pub(super) fn plan_transitions(&mut self, graph: &RenderGraph) {
        let mut states = BTreeMap::new();
        let mut writers = BTreeMap::new();
        let mut slots = BTreeMap::new();
        for allocation in self.allocations() {
            for &id in allocation.resources() {
                slots.insert(id, allocation.slot());
            }
        }
        let mut transitions = Vec::with_capacity(self.pass_count());
        for &id in self.execution_order() {
            let pass = graph.pass(id).unwrap();
            let mut barriers = Vec::with_capacity(pass.access_count());
            for access in pass.accesses() {
                let resource = access.resource();
                let key = slots
                    .get(&resource)
                    .copied()
                    .map(Storage::Slot)
                    .unwrap_or(Storage::External(resource));
                let after = state(
                    graph.resource(resource).unwrap().kind(),
                    pass.kind(),
                    access.is_write(),
                );
                let mut before = states
                    .insert(key, after)
                    .unwrap_or(ResourceState::Undefined);
                if after.writes() {
                    writers.insert(key, after);
                } else if before != after
                    && let Some(&writer) = writers.get(&key)
                {
                    before = writer;
                }
                barriers.push(ResourceBarrier::new(before, after));
            }
            transitions.push(barriers);
        }
        self.transitions = transitions;
    }
}
