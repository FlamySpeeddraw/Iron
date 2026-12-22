use super::{
    Entity, EntityId, SceneThreadingConfig,
    preparation::{Input, Packed},
    scene_jobs::SceneJobs,
};
use crate::{EngineError, EngineResult, JobSystem, Matrix4, Quaternion, Transform};
use std::collections::BTreeMap;

pub struct SceneThreading {
    config: SceneThreadingConfig,
    pub(super) jobs: JobSystem,
    transforms: SceneJobs<(EntityId, Transform), Node>,
    pub(super) packing: SceneJobs<Input, Packed>,
}
impl SceneThreading {
    pub fn new(config: SceneThreadingConfig) -> EngineResult<Self> {
        let jobs = JobSystem::new(config.worker_count).map_err(|e| EngineError(e.to_string()))?;
        Ok(Self {
            config,
            jobs,
            transforms: SceneJobs::new(),
            packing: SceneJobs::new(),
        })
    }
    pub fn config(&self) -> SceneThreadingConfig {
        self.config
    }
    pub(super) fn render_jobs(&self, n: usize) -> Option<&Self> {
        (self.config.parallel_render_queue
            && self.config.worker_count > 1
            && n >= self.config.minimum_render_items.max(2))
        .then_some(self)
    }
}

pub(super) type Node = (EntityId, Matrix4, Quaternion, bool);
fn resolve((id, parent, orientation, enabled): Node, local: Transform) -> EngineResult<Node> {
    let rotation = (orientation * local.rotation)
        .try_normalized()
        .ok_or_else(|| EngineError("Invalid entity rotation".into()))?;
    let world = parent * local.to_matrix();
    if !world.is_finite() {
        return Err(EngineError("Invalid entity transform".into()));
    }
    Ok((id, world, rotation, enabled))
}

pub(super) fn resolve_siblings(
    nodes: &mut [Node],
    entities: &BTreeMap<u64, Entity>,
    threading: Option<&SceneThreading>,
) -> EngineResult<usize> {
    let local = |id: EntityId| entities[&id.index()].transform().local();
    if let Some(t) = threading
        && t.config.parallel_transforms
        && t.config.worker_count > 1
        && nodes.len() >= t.config.minimum_transform_items.max(2)
    {
        let (_, parent, orientation, enabled) = nodes[0];
        let nodes = std::cell::Cell::from_mut(nodes).as_slice_of_cells();
        t.transforms.run(
            &t.jobs,
            nodes.len(),
            nodes.iter().map(|n| {
                let id = n.get().0;
                (id, local(id))
            }),
            move |(id, transform)| resolve((id, parent, orientation, enabled), transform),
            |i, node| nodes[i].set(node),
        )?;

        Ok(nodes.len())
    } else {
        for node in nodes {
            *node = resolve(*node, local(node.0))?;
        }
        Ok(0)
    }
}
