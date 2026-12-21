use std::collections::BTreeMap;

use super::{
    CompiledRenderGraph, RenderDependencyGraph, RenderGraph, RenderGraphError, RenderGraphResult,
    RenderPassId, RenderResourceAllocation, RenderResourceId, RenderResourceInterval,
};

#[derive(Debug, Default)]
pub struct RenderGraphCompiler;

impl RenderGraphCompiler {
    pub const fn new() -> Self {
        Self
    }

    pub fn validate(&self, graph: &RenderGraph) -> RenderGraphResult<()> {
        for resource in graph.resources() {
            if !resource.is_valid() {
                return Err(RenderGraphError::InvalidResourceDescriptor);
            }
        }

        for pass in graph.passes() {
            if !pass.is_valid() {
                return Err(RenderGraphError::InvalidPassDescriptor);
            }

            for access in pass.accesses() {
                if !graph.contains_resource(access.resource()) {
                    return Err(RenderGraphError::ResourceNotFound(access.resource()));
                }
            }

            for dependency in pass.dependencies() {
                if !graph.contains_pass(*dependency) {
                    return Err(RenderGraphError::PassNotFound(*dependency));
                }
            }
        }

        Ok(())
    }

    pub fn analyze_lifetimes(
        &self,
        graph: &RenderGraph,
        order: &[RenderPassId],
    ) -> RenderGraphResult<BTreeMap<RenderResourceId, RenderResourceInterval>> {
        let mut intervals = BTreeMap::<RenderResourceId, RenderResourceInterval>::new();

        for (index, pass_id) in order.iter().enumerate() {
            let pass = graph
                .pass(*pass_id)
                .ok_or(RenderGraphError::PassNotFound(*pass_id))?;

            for access in pass.accesses() {
                intervals
                    .entry(access.resource())
                    .and_modify(|interval| interval.include(index))
                    .or_insert_with(|| {
                        RenderResourceInterval::new(access.resource(), index, index)
                    });
            }
        }

        Ok(intervals)
    }

    pub fn plan_allocations(
        &self,
        graph: &RenderGraph,
        intervals: &BTreeMap<RenderResourceId, RenderResourceInterval>,
    ) -> RenderGraphResult<Vec<RenderResourceAllocation>> {
        let mut allocations = Vec::<RenderResourceAllocation>::new();

        let mut ordered: Vec<_> = intervals.values().copied().collect();

        ordered.sort_by_key(|interval| (interval.first_use(), interval.resource()));

        for interval in ordered {
            let resource = graph
                .resource(interval.resource())
                .ok_or(RenderGraphError::ResourceNotFound(interval.resource()))?;

            if resource.is_external() {
                continue;
            }

            let descriptor = resource.descriptor();

            if resource.is_transient()
                && let Some(allocation) = allocations.iter_mut().find(|allocation| {
                    allocation.descriptor() == descriptor
                        && allocation.resources().iter().all(|id| {
                            intervals
                                .get(id)
                                .is_some_and(|existing| !existing.overlaps(interval))
                        })
                })
            {
                allocation.add_resource(resource.id());
                continue;
            }

            let slot = allocations.len();

            allocations.push(RenderResourceAllocation::new(
                slot,
                descriptor,
                resource.id(),
            ));
        }

        Ok(allocations)
    }

    pub fn compile(&self, graph: &RenderGraph) -> RenderGraphResult<CompiledRenderGraph> {
        self.validate(graph)?;

        let dependencies = RenderDependencyGraph::build(graph)?;

        let execution_order = dependencies.topological_sort()?;

        let intervals = self.analyze_lifetimes(graph, &execution_order)?;

        let allocations = self.plan_allocations(graph, &intervals)?;

        Ok(CompiledRenderGraph::new(
            graph.id(),
            graph.revision(),
            dependencies,
            execution_order,
            intervals,
            allocations,
        ))
    }
}
