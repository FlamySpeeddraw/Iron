use super::EntityId;
use crate::{Camera, EngineError, EngineResult, Projection, Vector3};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LodMetric {
    Distance,
    ProjectedDiameter,
}

#[derive(Clone, Copy, Debug)]
pub struct LodLevel {
    pub mesh: usize,
    pub threshold: f32,
}

#[derive(Clone, Debug)]
pub struct LodChain {
    metric: LodMetric,
    pub(super) levels: Vec<LodLevel>,
    hysteresis: f32,
}

impl LodChain {
    pub fn new(metric: LodMetric, levels: Vec<LodLevel>, hysteresis: f32) -> EngineResult<Self> {
        if levels.is_empty() || !(0.0..1.0).contains(&hysteresis) {
            return Err(EngineError("Invalid LOD levels or hysteresis".into()));
        }
        for (i, level) in levels.iter().enumerate() {
            if !level.threshold.is_finite()
                || level.threshold <= 0.0
                || !(level.threshold * (1.0 + hysteresis)).is_finite()
                || levels[..i].iter().any(|other| other.mesh == level.mesh)
                || i > 0
                    && match metric {
                        LodMetric::Distance => levels[i - 1].threshold >= level.threshold,
                        LodMetric::ProjectedDiameter => levels[i - 1].threshold <= level.threshold,
                    }
            {
                return Err(EngineError("Invalid LOD mesh or threshold order".into()));
            }
        }
        Ok(Self {
            metric,
            levels,
            hysteresis,
        })
    }

    fn select(&self, value: f32, previous: Option<usize>) -> usize {
        let mut current = previous.unwrap_or(0);
        let margin = if previous.is_some() {
            self.hysteresis
        } else {
            0.0
        };
        let coarser = |threshold: f32, delta: f32| match self.metric {
            LodMetric::Distance => value >= threshold * (1.0 + delta),
            LodMetric::ProjectedDiameter => value <= threshold * (1.0 - delta),
        };
        while current < self.levels.len() && coarser(self.levels[current].threshold, margin) {
            current += 1;
        }
        while current > 0 && !coarser(self.levels[current - 1].threshold, -margin) {
            current -= 1;
        }
        current
    }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub(super) enum Key {
    Instance(usize),
    Entity(EntityId),
}

#[derive(Default)]
pub(super) struct LodSystem {
    chains: HashMap<usize, (LodChain, f32)>,
    previous: HashMap<Key, (usize, usize)>,
    next: HashMap<Key, (usize, usize)>,
    pub max_vertices: u32,
}

impl LodSystem {
    pub fn configure(
        &mut self,
        meshes: &mut [[f32; 4]],
        base: usize,
        chain: Option<LodChain>,
    ) -> EngineResult<()> {
        let original = |mesh: usize| self.chains.get(&mesh).map_or(meshes[mesh][2], |c| c.1);
        if base >= meshes.len() {
            return Err(EngineError("Unknown LOD base mesh".into()));
        }
        let radius = original(base);
        if let Some(chain) = chain {
            let mut bound = radius;
            let mut vertices = meshes[base][1].to_bits();
            for level in &chain.levels {
                let mesh = meshes
                    .get(level.mesh)
                    .ok_or_else(|| EngineError("Unknown LOD mesh".into()))?;
                if mesh[1].to_bits() >= vertices {
                    return Err(EngineError(
                        "LOD meshes must have decreasing vertex counts".into(),
                    ));
                }
                vertices = mesh[1].to_bits();
                bound = bound.max(original(level.mesh));
            }
            meshes[base][2] = bound;
            self.chains.insert(base, (chain, radius));
        } else {
            meshes[base][2] = radius;
            self.chains.remove(&base);
        }
        self.reset();
        Ok(())
    }

    pub fn reset(&mut self) {
        self.previous.clear();
        self.next.clear();
    }

    pub fn level(&self, key: Key) -> Option<usize> {
        self.previous.get(&key).map(|&(_, level)| level)
    }

    pub fn commit(&mut self) {
        std::mem::swap(&mut self.previous, &mut self.next);
    }

    pub fn begin<'a>(
        &'a mut self,
        camera: &Camera,
        height: u32,
        ids: &'a [EntityId],
        instances: usize,
    ) -> Option<LodFrame<'a>> {
        self.next.clear();
        self.max_vertices = 0;
        if self.chains.is_empty() {
            return None;
        }
        let (scale, near) = match camera.projection() {
            Projection::Perspective { fov_y, near, .. } => {
                (height as f32 / (0.5 * fov_y).tan(), Some(near))
            }
            Projection::Orthographic { height: span, .. } => (2.0 * height as f32 / span, None),
        };
        Some(LodFrame {
            system: self,
            origin: camera.position(),
            forward: camera.forward(),
            scale,
            near,
            ids,
            instances,
        })
    }
}

pub(super) struct LodFrame<'a> {
    system: &'a mut LodSystem,
    origin: Vector3,
    forward: Vector3,
    scale: f32,
    near: Option<f32>,
    ids: &'a [EntityId],
    instances: usize,
}

impl LodFrame<'_> {
    pub fn apply(
        &mut self,
        index: usize,
        base: usize,
        data: &mut [[f32; 4]; 6],
        meshes: &[[f32; 4]],
    ) {
        if let Some((chain, _)) = self.system.chains.get(&base) {
            let key = if index < self.instances {
                Key::Instance(index)
            } else {
                Key::Entity(self.ids[index - self.instances])
            };
            let old = self
                .system
                .previous
                .get(&key)
                .filter(|&&(mesh, _)| mesh == base)
                .map(|&(_, level)| level);
            let [x, y, z, radius] = data[0];
            let offset = Vector3::new(x, y, z) - self.origin;
            let metric = match chain.metric {
                LodMetric::Distance => offset.length(),
                LodMetric::ProjectedDiameter => {
                    let diameter = self.scale * radius;
                    match self.near {
                        Some(near) => diameter / offset.dot(self.forward).max(near),
                        None => diameter,
                    }
                }
            };
            let level = chain.select(metric, old);
            self.system.next.insert(key, (base, level));
            if level != 0 {
                let selected = meshes[chain.levels[level - 1].mesh];
                data[2][..2].copy_from_slice(&selected[..2]);
            }
        }
        self.system.max_vertices = self.system.max_vertices.max(data[2][1].to_bits());
    }
}

#[cfg(test)]
mod tests;
