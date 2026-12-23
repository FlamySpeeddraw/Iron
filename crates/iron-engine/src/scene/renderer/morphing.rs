use super::{EngineError, EngineResult, Mesh, SceneRenderer, push};
use std::ops::Range;

pub(super) struct Morphing {
    start: usize,
    ranges: Vec<Option<Range<usize>>>,
    weights: Vec<[f32; 4]>,
}

impl Morphing {
    pub fn layout(meshes: &[&Mesh]) -> EngineResult<(u64, u64)> {
        let mut rows = 0u64;
        let mut deltas = 0u64;
        for mesh in meshes {
            let count = mesh.morphs.len() as u64;
            if count == 0 {
                continue;
            }
            if mesh.occluder {
                return Err(EngineError(
                    "Morph targets cannot be static occluders".into(),
                ));
            }
            if count > u32::MAX as u64 / (2 * mesh.vertex_count() as u64) {
                return Err(EngineError("Morph data address overflow".into()));
            }
            rows += count.div_ceil(4);
            deltas += 2 * count * mesh.vertex_count() as u64;
            if deltas > u32::MAX as u64 {
                return Err(EngineError("Morph data address overflow".into()));
            }
        }
        Ok((rows, deltas))
    }
    pub fn new(meshes: &[&Mesh], start: usize, rows: usize) -> Self {
        let mut offset = 0;
        let ranges = if rows == 0 {
            Vec::new()
        } else {
            meshes
                .iter()
                .map(|mesh| {
                    let len = mesh.morphs.len();
                    let range = offset..offset + len;
                    offset += len.next_multiple_of(4);
                    (len > 0).then_some(range)
                })
                .collect()
        };
        Self {
            start,
            ranges,
            weights: vec![[0.; 4]; rows],
        }
    }
    pub fn rows(&self) -> usize {
        self.weights.len()
    }
    fn set(&mut self, mesh: usize, values: &[f32]) -> EngineResult<()> {
        let range = self
            .ranges
            .get(mesh)
            .and_then(Option::as_ref)
            .ok_or_else(|| EngineError("Expected a mesh with morph targets".into()))?;
        if range.len() != values.len() || values.iter().any(|w| !(-1.0..=1.).contains(w)) {
            return Err(EngineError(
                "Expected one morph weight in [-1, 1] per target".into(),
            ));
        }
        self.weights.as_flattened_mut()[range.clone()].copy_from_slice(values);
        Ok(())
    }
    pub fn append(&self, words: &mut Vec<[u8; 4]>) {
        if self.weights.is_empty() {
            return;
        }
        words.resize(super::HEADER + self.start * 4, [0; 4]);
        for &row in &self.weights {
            push(words, row);
        }
    }
    pub fn write_deltas(&self, meshes: &[&Mesh], words: &mut Vec<[u8; 4]>) {
        for (mesh, range) in meshes.iter().zip(&self.ranges) {
            let Some(range) = range else { continue };
            let base = (self.start + range.start / 4) as u32;
            for i in 0..mesh.vertex_count() {
                for target in &mesh.morphs {
                    let delta = target.deltas[i];
                    let [x, y, z] = delta.position;
                    push(words, [x, y, z, f32::from_bits(range.len() as u32)]);
                    let [x, y, z] = delta.normal;
                    push(words, [x, y, z, f32::from_bits(base)]);
                }
            }
        }
    }
}
impl SceneRenderer {
    pub fn set_morph_weights(&mut self, mesh: usize, values: &[f32]) -> EngineResult<()> {
        self.morphing.set(mesh, values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MorphDelta, MorphTarget, Vertex};
    fn triangle() -> Mesh {
        Mesh::new(vec![
            Vertex {
                position: [1., 0., 0.],
                normal: [0., 0., 1.]
            };
            3
        ])
        .unwrap()
    }
    fn target(name: &str, x: f32) -> MorphTarget {
        MorphTarget {
            name: name.into(),
            deltas: vec![
                MorphDelta {
                    position: [x, 0., 0.],
                    ..Default::default()
                };
                3
            ],
        }
    }
    #[test]
    fn rejects_malformed_shapes() {
        let mut short = target("short", 1.);
        short.deltas.pop();
        let mut invalid = target("normal", 1.);
        invalid.deltas[2].normal[1] = f32::NAN;
        for targets in [
            vec![short],
            vec![invalid],
            vec![target("", 0.)],
            vec![target("a", 1.), target("a", 2.)],
            vec![target("overflow", f32::MAX)],
        ] {
            assert!(triangle().with_morph_targets(targets).is_err());
        }
    }
    #[test]
    fn signed_envelope_covers_combined_displacements() {
        let m = triangle()
            .with_morph_targets(vec![target("left", -2.), target("right", 3.)])
            .unwrap();
        assert_eq!(m.radius, 6.);
        assert_eq!(m.morph_targets()[1].name, "right");
        assert!(Morphing::layout(&[&m.with_occluder(true)]).is_err());
    }
    #[test]
    fn weights_are_independent_aligned_and_atomic() {
        let a = triangle()
            .with_morph_targets((0..5).map(|i| target(&i.to_string(), 1.)).collect())
            .unwrap();
        let b = triangle();
        let c = triangle()
            .with_morph_targets(vec![target("end", 2.)])
            .unwrap();
        let meshes = [&a, &b, &c];
        assert_eq!(Morphing::layout(&meshes).unwrap(), (3, 36));
        let mut m = Morphing::new(&meshes, 7, 3);
        m.set(0, &[1., 0., 0., 0., -0.5]).unwrap();
        m.set(2, &[0.75]).unwrap();
        assert!(m.set(1, &[]).is_err());
        for v in [f32::NAN, 1.01, -1.01] {
            assert!(m.set(2, &[v]).is_err());
        }
        assert!(m.set(0, &[0.]).is_err());
        assert_eq!(
            m.weights,
            [[1., 0., 0., 0.], [-0.5, 0., 0., 0.], [0.75, 0., 0., 0.]]
        );
        let mut words = Vec::new();
        m.write_deltas(&meshes, &mut words);
        assert_eq!(words.len(), 36 * 4);
        assert_eq!(u32::from_ne_bytes(words[7]), 7);
        assert_eq!(u32::from_ne_bytes(words[30 * 4 + 7]), 9);
    }
}
