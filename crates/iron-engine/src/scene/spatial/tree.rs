use super::SpatialPartition;
use crate::{Aabb, BoundingSphere, Vector3};
use std::ops::Range;

const LEAF_SIZE: usize = 16;

pub(super) struct Node {
    pub bounds: Aabb,
    pub depth: u32,
    pub items: Range<usize>,
    pub end: usize,
    initial_extent: f32,
}

#[derive(Default)]
pub(super) struct Tree {
    pub nodes: Vec<Node>,
    pub order: Vec<usize>,
}

fn bounds(order: &[usize], spheres: &[BoundingSphere]) -> Aabb {
    let first = spheres[order[0]];
    let mut lo = first.center() - Vector3::splat(first.radius());
    let mut hi = first.center() + Vector3::splat(first.radius());
    for &index in &order[1..] {
        let sphere = spheres[index];
        let r = Vector3::splat(sphere.radius());
        lo = lo.min(sphere.center() - r);
        hi = hi.max(sphere.center() + r);
    }
    Aabb::new(lo, hi).unwrap()
}

fn extent(size: Vector3) -> f32 {
    size.x.max(size.y).max(size.z)
}

impl Tree {
    pub fn rebuild(&mut self, kind: SpatialPartition, spheres: &[BoundingSphere]) {
        self.nodes.clear();
        self.order.clear();
        self.order.extend(0..spheres.len());
        if !spheres.is_empty() {
            let root = bounds(&self.order, spheres);
            self.split(
                kind,
                spheres,
                0..spheres.len(),
                root.center(),
                extent(root.extents()),
                0,
            );
        }
    }

    fn split(
        &mut self,
        kind: SpatialPartition,
        spheres: &[BoundingSphere],
        items: Range<usize>,
        center: Vector3,
        half: f32,
        depth: u32,
    ) {
        let id = self.nodes.len();
        let region = bounds(&self.order[items.clone()], spheres);
        self.nodes.push(Node {
            bounds: region,
            depth,
            items: items.clone(),
            end: id + 1,
            initial_extent: extent(region.extents()),
        });
        if items.len() <= LEAF_SIZE || depth >= 20 {
            return;
        }
        match kind {
            SpatialPartition::Bvh => {
                let size = region.extents();
                let coord = |i: usize| {
                    let p = spheres[i].center();
                    if size.x >= size.y && size.x >= size.z {
                        p.x
                    } else if size.y >= size.z {
                        p.y
                    } else {
                        p.z
                    }
                };
                let mid = items.len() / 2;
                self.order[items.clone()]
                    .select_nth_unstable_by(mid, |&a, &b| coord(a).total_cmp(&coord(b)));
                let split = items.start + mid;
                for child in [items.start..split, split..items.end] {
                    self.split(kind, spheres, child, center, half, depth + 1);
                }
            }
            SpatialPartition::Octree => {
                let octant = |&i: &usize| {
                    let p = spheres[i].center();
                    u8::from(p.x >= center.x)
                        | (u8::from(p.y >= center.y) << 1)
                        | (u8::from(p.z >= center.z) << 2)
                };
                if half <= f32::EPSILON
                    || self.order[items.clone()]
                        .iter()
                        .all(|&i| spheres[i].center() == spheres[self.order[items.start]].center())
                {
                    return;
                }
                self.order[items.clone()].sort_unstable_by_key(octant);
                let mut start = items.start;
                while start < items.end {
                    let oct = octant(&self.order[start]);
                    let end =
                        start + self.order[start..items.end].partition_point(|i| octant(i) == oct);
                    let step = |mask: u8| {
                        if oct & mask == 0 {
                            -half * 0.5
                        } else {
                            half * 0.5
                        }
                    };
                    let next = center + Vector3::new(step(1), step(2), step(4));
                    self.split(kind, spheres, start..end, next, half * 0.5, depth + 1);
                    start = end;
                }
            }
        }
        self.nodes[id].end = self.nodes.len();
    }

    pub fn refit(&mut self, spheres: &[BoundingSphere]) -> bool {
        for id in (0..self.nodes.len()).rev() {
            let node = &self.nodes[id];
            let mut child = id + 1;
            let updated = if child == node.end {
                bounds(&self.order[node.items.clone()], spheres)
            } else {
                let mut region = self.nodes[child].bounds;
                child = self.nodes[child].end;
                while child < node.end {
                    region = region.union(self.nodes[child].bounds);
                    child = self.nodes[child].end;
                }
                region
            };
            if extent(updated.extents()) > node.initial_extent.max(0.001) * 4. {
                return false;
            }
            self.nodes[id].bounds = updated;
        }
        true
    }
}
