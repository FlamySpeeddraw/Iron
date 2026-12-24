mod dot;
mod inspector;
pub use inspector::{ResourceInspection, ResourceWarning};
mod text;

use super::{
    CompiledRenderGraph, RenderAccessMode, RenderGraph, RenderGraphError, RenderGraphResult,
    RenderPass, RenderResource, RenderResourceId,
};
use std::collections::BTreeMap;

pub struct RenderGraphView<'a> {
    graph: &'a RenderGraph,
    passes: Vec<&'a RenderPass>,
    edges: Vec<(usize, usize)>,
    rows: BTreeMap<RenderResourceId, Row<'a>>,
    compiled: &'a CompiledRenderGraph,
}

struct Row<'a> {
    resource: &'a RenderResource,
    accesses: Vec<(usize, RenderAccessMode)>,
    target: Option<usize>,
}

impl CompiledRenderGraph {
    pub fn visualization<'a>(
        &'a self,
        graph: &'a RenderGraph,
    ) -> RenderGraphResult<RenderGraphView<'a>> {
        if !self.is_current(graph) {
            return Err(RenderGraphError::StaleCompilation);
        }
        let mut rows: BTreeMap<_, _> = graph
            .resources()
            .map(|resource| {
                (
                    resource.id(),
                    Row {
                        resource,
                        accesses: Vec::new(),
                        target: None,
                    },
                )
            })
            .collect();
        let mut indices = BTreeMap::new();
        let mut passes = Vec::with_capacity(self.pass_count());
        let mut edges = Vec::with_capacity(self.dependencies().edge_count());
        for (i, &id) in self.execution_order().iter().enumerate() {
            let pass = graph.pass(id).ok_or(RenderGraphError::StaleCompilation)?;
            for dep in self.dependencies().dependencies(id).into_iter().flatten() {
                edges.push((
                    *indices.get(dep).ok_or(RenderGraphError::StaleCompilation)?,
                    i,
                ));
            }
            indices.insert(id, i);
            for access in pass.accesses() {
                rows.get_mut(&access.resource())
                    .ok_or(RenderGraphError::StaleCompilation)?
                    .accesses
                    .push((i, access.mode()));
            }
            passes.push(pass);
        }
        Ok(RenderGraphView {
            graph,
            passes,
            edges,
            rows,
            compiled: self,
        })
    }
}

impl RenderGraphView<'_> {
    pub(crate) fn set_targets(&mut self, targets: impl Iterator<Item = (RenderResourceId, usize)>) {
        for (id, slot) in targets {
            if let Some(row) = self.rows.get_mut(&id) {
                row.target = Some(slot);
            }
        }
    }
    fn labels(&self, row: &Row<'_>) -> String {
        use std::fmt::Write;
        let id = row.resource.id();
        let mut s = if let Some(t) = self.compiled.interval(id) {
            format!("P{}..P{}", t.first_use(), t.last_use())
        } else {
            "Unused".into()
        };
        if let Some(a) = self.compiled.allocation(id) {
            write!(s, "  A{}", a.slot()).unwrap();
            if a.is_aliased() {
                s.push_str(" shared");
            }
        }
        if let Some(t) = row.target {
            write!(s, "  T{t}").unwrap();
        }
        s
    }
}
