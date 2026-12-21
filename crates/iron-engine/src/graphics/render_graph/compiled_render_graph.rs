use std::collections::BTreeMap;

use super::{
    RenderDependencyGraph, RenderGraph, RenderGraphId, RenderPassId, RenderResourceAllocation,
    RenderResourceId, RenderResourceInterval,
};

#[derive(Debug)]
pub struct CompiledRenderGraph {
    graph: RenderGraphId,
    revision: u64,
    dependencies: RenderDependencyGraph,
    execution_order: Vec<RenderPassId>,
    intervals: BTreeMap<RenderResourceId, RenderResourceInterval>,
    allocations: Vec<RenderResourceAllocation>,
}

impl CompiledRenderGraph {
    pub(crate) fn new(
        graph: RenderGraphId,
        revision: u64,
        dependencies: RenderDependencyGraph,
        execution_order: Vec<RenderPassId>,
        intervals: BTreeMap<RenderResourceId, RenderResourceInterval>,
        allocations: Vec<RenderResourceAllocation>,
    ) -> Self {
        Self {
            graph,
            revision,
            dependencies,
            execution_order,
            intervals,
            allocations,
        }
    }

    pub const fn graph(&self) -> RenderGraphId {
        self.graph
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn dependencies(&self) -> &RenderDependencyGraph {
        &self.dependencies
    }

    pub fn execution_order(&self) -> &[RenderPassId] {
        &self.execution_order
    }

    pub fn pass_count(&self) -> usize {
        self.execution_order.len()
    }

    pub fn resource_count(&self) -> usize {
        self.intervals.len()
    }

    pub fn allocation_count(&self) -> usize {
        self.allocations.len()
    }

    pub fn intervals(&self) -> impl Iterator<Item = &RenderResourceInterval> + '_ {
        self.intervals.values()
    }

    pub fn interval(&self, resource: RenderResourceId) -> Option<RenderResourceInterval> {
        self.intervals.get(&resource).copied()
    }

    pub fn allocations(&self) -> &[RenderResourceAllocation] {
        &self.allocations
    }

    pub fn allocation(&self, resource: RenderResourceId) -> Option<&RenderResourceAllocation> {
        self.allocations
            .iter()
            .find(|allocation| allocation.contains(resource))
    }

    pub fn allocation_slot(&self, resource: RenderResourceId) -> Option<usize> {
        self.allocation(resource)
            .map(RenderResourceAllocation::slot)
    }

    pub fn saved_allocations(&self) -> usize {
        self.allocations
            .iter()
            .map(|allocation| allocation.resource_count().saturating_sub(1))
            .sum()
    }

    pub fn is_current(&self, graph: &RenderGraph) -> bool {
        self.graph == graph.id() && self.revision == graph.revision()
    }
}
