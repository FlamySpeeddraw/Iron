#[cfg(test)]
mod tests;
mod tree;

use super::EntityId;
use crate::{Aabb, BoundingSphere, EngineError, EngineResult, Frustum, Intersection, Vector3};
use tree::Tree;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpatialPartition {
    Bvh,
    Octree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpatialObject {
    Instance(usize),
    Entity(EntityId),
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialStats {
    pub nodes: usize,
    pub rebuilt: bool,
    pub refitted: bool,
    pub frustum_nodes: usize,
    pub frustum_objects: usize,
    pub occlusion_nodes: usize,
    pub occlusion_grouped: usize,
}

pub struct SpatialIndex {
    kind: SpatialPartition,
    tree: Tree,
    spheres: Vec<BoundingSphere>,
    entities: Vec<EntityId>,
    flags: Vec<u8>,
    stats: SpatialStats,
}

impl SpatialIndex {
    pub(super) fn new(kind: SpatialPartition) -> Self {
        Self {
            kind,
            tree: Tree::default(),
            spheres: Vec::new(),
            entities: Vec::new(),
            flags: Vec::new(),
            stats: SpatialStats::default(),
        }
    }

    pub fn partition(&self) -> SpatialPartition {
        self.kind
    }
    pub fn stats(&self) -> SpatialStats {
        self.stats
    }
    pub fn len(&self) -> usize {
        self.spheres.len()
    }
    pub fn is_empty(&self) -> bool {
        self.spheres.is_empty()
    }

    fn key(&self, i: usize) -> SpatialObject {
        let start = self.len() - self.entities.len();
        if i < start {
            SpatialObject::Instance(i)
        } else {
            SpatialObject::Entity(self.entities[i - start])
        }
    }

    pub fn bounding_spheres(&self) -> impl Iterator<Item = (SpatialObject, BoundingSphere)> + '_ {
        self.spheres
            .iter()
            .enumerate()
            .map(|(i, &s)| (self.key(i), s))
    }
    pub fn draw_nodes(&self, draw: &mut crate::DebugDraw, max_depth: u32, color: Vector3) {
        let mut i = 0;
        while let Some(node) = self.tree.nodes.get(i) {
            draw.aabb(node.bounds, color);
            i = if node.depth >= max_depth {
                node.end
            } else {
                i + 1
            };
        }
    }
    pub fn query_aabb(&self, area: Aabb, mut visit: impl FnMut(SpatialObject)) {
        self.query(
            |b| area.intersects(b),
            |s| s.intersects_aabb(area),
            &mut visit,
        );
    }

    pub fn query_sphere(&self, area: BoundingSphere, mut visit: impl FnMut(SpatialObject)) {
        self.query(
            |b| area.intersects_aabb(b),
            |s| s.intersects(area),
            &mut visit,
        );
    }

    pub fn query_frustum(&self, area: &Frustum, mut visit: impl FnMut(SpatialObject)) {
        self.query(
            |b| area.intersects_aabb(b),
            |s| area.intersects_sphere(s),
            &mut visit,
        );
    }

    fn query(
        &self,
        overlaps: impl Fn(Aabb) -> bool,
        hit: impl Fn(BoundingSphere) -> bool,
        visit: &mut impl FnMut(SpatialObject),
    ) {
        let mut id = 0;
        while id < self.tree.nodes.len() {
            let node = &self.tree.nodes[id];
            if !overlaps(node.bounds) {
                id = node.end;
                continue;
            }
            id += 1;
            if id == node.end {
                for &i in &self.tree.order[node.items.clone()] {
                    if hit(self.spheres[i]) {
                        visit(self.key(i));
                    }
                }
            }
        }
    }

    pub(super) fn update(&mut self, data: &[[u8; 4]], ids: &[EntityId]) -> EngineResult<()> {
        let count = data.len() / 24;
        let rebuild = count != self.len() || ids != self.entities;
        let mut moved = false;
        self.spheres.truncate(count);
        for (i, words) in data.as_chunks::<24>().0.iter().enumerate() {
            let value = |j: usize| f32::from_ne_bytes(words[j]);
            let p = Vector3::new(value(0), value(1), value(2));
            let radius = value(3);
            if let Some(old) = self.spheres.get(i)
                && old.center() == p
                && old.radius() == radius
            {
                continue;
            }
            let Some(sphere) = BoundingSphere::new(p, radius).filter(|s| s.aabb().is_some()) else {
                self.spheres.clear();
                self.tree = Tree::default();
                self.entities.clear();
                return Err(EngineError("Invalid spatial bounds".into()));
            };
            if i == self.len() {
                self.spheres.push(sphere);
            } else {
                self.spheres[i] = sphere;
            }
            moved = true;
        }
        self.stats = SpatialStats::default();
        if rebuild || (moved && !self.tree.refit(&self.spheres)) {
            self.entities.clear();
            self.entities.extend_from_slice(ids);
            self.tree.rebuild(self.kind, &self.spheres);
            self.stats.rebuilt = true;
        } else {
            self.stats.refitted = moved;
        }
        self.stats.nodes = self.tree.nodes.len();
        self.flags.resize(count, 0);
        self.flags.fill(0);
        Ok(())
    }

    pub(super) fn cull(&mut self, frustum: &Frustum, words: &mut Vec<[u8; 4]>) -> usize {
        let mut id = 0;
        while id < self.tree.nodes.len() {
            let node = &self.tree.nodes[id];
            self.stats.frustum_nodes += 1;
            match frustum.classify_aabb(node.bounds) {
                Intersection::Outside => {
                    for &i in &self.tree.order[node.items.clone()] {
                        self.flags[i] = 1;
                    }
                }
                Intersection::Inside => {}
                Intersection::Intersecting if id + 1 < node.end => {
                    id += 1;
                    continue;
                }
                Intersection::Intersecting => {
                    self.stats.frustum_objects += node.items.len();
                    for &i in &self.tree.order[node.items.clone()] {
                        self.flags[i] = u8::from(!frustum.intersects_sphere(self.spheres[i]));
                    }
                }
            }
            id = node.end;
        }
        let mut rejected = 0;
        for (i, &flag) in self.flags.iter().enumerate() {
            if flag == 0 {
                words.extend([(i as u32).to_ne_bytes(), [0; 4], [0; 4], [0; 4]]);
            } else {
                rejected += 1;
            }
        }
        rejected
    }

    pub(super) fn occlude(&mut self, hidden: impl Fn(Aabb) -> bool) {
        let mut id = 0;
        while id < self.tree.nodes.len() {
            let node = &self.tree.nodes[id];
            self.stats.occlusion_nodes += 1;
            if hidden(node.bounds) {
                for &i in &self.tree.order[node.items.clone()] {
                    if self.flags[i] == 0 {
                        self.flags[i] = 2;
                        self.stats.occlusion_grouped += 1;
                    }
                }
                id = node.end;
            } else {
                id += 1;
            }
        }
    }

    pub(super) fn hidden(&self, i: usize) -> bool {
        self.flags[i] == 2
    }
}
