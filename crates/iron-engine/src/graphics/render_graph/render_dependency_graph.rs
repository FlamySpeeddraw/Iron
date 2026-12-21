use std::collections::{BTreeMap, BTreeSet};

use super::{RenderGraph, RenderGraphError, RenderGraphResult, RenderPassId, RenderResourceId};

#[derive(Debug, Default)]
struct ResourceHistory {
    last_writer: Option<RenderPassId>,
    readers: BTreeSet<RenderPassId>,
}

#[derive(Debug, Default, Clone)]
pub struct RenderDependencyGraph {
    incoming: BTreeMap<RenderPassId, BTreeSet<RenderPassId>>,
    outgoing: BTreeMap<RenderPassId, BTreeSet<RenderPassId>>,
}

impl RenderDependencyGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn node_count(&self) -> usize {
        self.incoming.len()
    }

    pub fn edge_count(&self) -> usize {
        self.outgoing.values().map(BTreeSet::len).sum()
    }

    pub fn contains(&self, pass: RenderPassId) -> bool {
        self.incoming.contains_key(&pass)
    }

    pub fn dependencies(&self, pass: RenderPassId) -> Option<&BTreeSet<RenderPassId>> {
        self.incoming.get(&pass)
    }

    pub fn dependents(&self, pass: RenderPassId) -> Option<&BTreeSet<RenderPassId>> {
        self.outgoing.get(&pass)
    }

    pub fn add_node(&mut self, pass: RenderPassId) {
        self.incoming.entry(pass).or_default();
        self.outgoing.entry(pass).or_default();
    }

    pub fn add_edge(&mut self, before: RenderPassId, after: RenderPassId) -> RenderGraphResult<()> {
        if before == after {
            return Err(RenderGraphError::SelfDependency(before));
        }

        if !self.contains(before) {
            return Err(RenderGraphError::PassNotFound(before));
        }

        if !self.contains(after) {
            return Err(RenderGraphError::PassNotFound(after));
        }

        self.outgoing
            .get_mut(&before)
            .ok_or(RenderGraphError::PassNotFound(before))?
            .insert(after);

        self.incoming
            .get_mut(&after)
            .ok_or(RenderGraphError::PassNotFound(after))?
            .insert(before);

        Ok(())
    }

    pub fn build(graph: &RenderGraph) -> RenderGraphResult<Self> {
        let mut result = Self::new();

        let mut histories = BTreeMap::<RenderResourceId, ResourceHistory>::new();

        for pass in graph.passes() {
            result.add_node(pass.id());
        }

        for pass in graph.passes() {
            for dependency in pass.dependencies() {
                result.add_edge(*dependency, pass.id())?;
            }

            for access in pass.accesses() {
                let resource = graph
                    .resource(access.resource())
                    .ok_or(RenderGraphError::ResourceNotFound(access.resource()))?;

                let history = histories.entry(resource.id()).or_default();

                if access.is_read() {
                    if let Some(writer) = history.last_writer {
                        result.add_edge(writer, pass.id())?;
                    } else if resource.is_transient() {
                        return Err(RenderGraphError::UninitializedResource {
                            pass: pass.id(),
                            resource: resource.id(),
                        });
                    }
                }

                if access.is_write() {
                    if let Some(writer) = history.last_writer {
                        result.add_edge(writer, pass.id())?;
                    }

                    for reader in &history.readers {
                        result.add_edge(*reader, pass.id())?;
                    }

                    history.readers.clear();
                    history.last_writer = Some(pass.id());
                } else if access.is_read() {
                    history.readers.insert(pass.id());
                }
            }
        }

        Ok(result)
    }

    pub fn topological_sort(&self) -> RenderGraphResult<Vec<RenderPassId>> {
        let mut degrees: BTreeMap<_, _> = self
            .incoming
            .iter()
            .map(|(pass, dependencies)| (*pass, dependencies.len()))
            .collect();

        let mut ready: BTreeSet<_> = degrees
            .iter()
            .filter_map(|(pass, degree)| (*degree == 0).then_some(*pass))
            .collect();

        let mut order = Vec::with_capacity(self.node_count());

        while let Some(pass) = ready.pop_first() {
            order.push(pass);

            if let Some(dependents) = self.outgoing.get(&pass) {
                for dependent in dependents {
                    let degree = degrees
                        .get_mut(dependent)
                        .ok_or(RenderGraphError::PassNotFound(*dependent))?;

                    *degree -= 1;

                    if *degree == 0 {
                        ready.insert(*dependent);
                    }
                }
            }
        }

        if order.len() != self.node_count() {
            return Err(RenderGraphError::CyclicDependency);
        }

        Ok(order)
    }
}
