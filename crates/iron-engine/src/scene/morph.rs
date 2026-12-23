use super::Mesh;
use crate::{EngineError, EngineResult, Vector3};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default)]
pub struct MorphDelta {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}
#[derive(Debug)]
pub struct MorphTarget {
    pub name: String,
    pub deltas: Vec<MorphDelta>,
}
impl Mesh {
    pub fn morph_targets(&self) -> &[MorphTarget] {
        &self.morphs
    }
    pub fn with_morph_targets(mut self, targets: Vec<MorphTarget>) -> EngineResult<Self> {
        let mut names = HashSet::with_capacity(targets.len());
        for target in &targets {
            if target.name.trim().is_empty()
                || !names.insert(target.name.as_str())
                || target.deltas.len() != self.vertex_count()
            {
                return Err(EngineError(
                    "Expected distinct named morph targets with one delta per vertex".into(),
                ));
            }
        }
        let mut radius = 0f32;
        for (i, v) in self.vertices.iter().enumerate() {
            let mut p = Vector3::from_array(v.position).abs();
            let mut n = Vector3::from_array(v.normal).abs();
            for target in &targets {
                let d = target.deltas[i];
                p += Vector3::from_array(d.position).abs();
                n += Vector3::from_array(d.normal).abs();
            }
            let bound = p.length_squared().sqrt();
            if !bound.is_finite() || !n.length_squared().is_finite() {
                return Err(EngineError("Invalid morph delta or bounds overflow".into()));
            }
            radius = radius.max(bound);
        }
        self.radius = radius;
        self.morphs = targets;
        Ok(self)
    }
}
