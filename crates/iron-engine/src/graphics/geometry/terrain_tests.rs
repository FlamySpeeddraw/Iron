use super::*;
use crate::{Vector2, Vector3};
use std::collections::HashMap;

fn map() -> HeightMap {
    HeightMap::new(
        17,
        17,
        0.5,
        (0..289).map(|i| ((i * 37) % 29) as f32 * 0.125).collect(),
    )
    .unwrap()
}
#[test]
fn rejects_bad_samples_chunks_and_strides() {
    assert!(HeightMap::new(2, 2, 1., vec![1.; 3]).is_err());
    assert!(HeightMap::new(2, 2, 1., vec![f32::NAN; 4]).is_err());
    assert!(HeightMap::new(2, 2, 0., vec![0.; 4]).is_err());
    let m = map();
    assert_eq!(m.height(17, 0), None);
    assert!(m.chunk_grid(0).is_err());
    assert!(m.chunk_grid(3).is_err());
    assert!(m.chunk([2, 0], 8).is_err());
    let chunk = m.chunk([0, 0], 8).unwrap();
    assert!(chunk.geometry(4).is_err());
    assert!(chunk.geometry(u32::MAX).is_err());
}
#[test]
fn every_level_covers_the_chunk_without_holes() {
    let m = map();
    let chunk = m.chunk([0, 0], 8).unwrap();
    let mut previous = usize::MAX;
    for level in 0..=3 {
        let g = chunk.geometry(level).unwrap();
        assert!(g.triangle_count() < previous);
        previous = g.triangle_count();
        let mut edges = HashMap::new();
        let mut area = 0.;
        for tri in g.indices().as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| g.vertices()[i as usize].position);
            let twice = (b - a).cross(c - a).y;
            assert!(twice > 0.);
            area += twice * 0.5;
            for j in 0..3 {
                let a = tri[j];
                let b = tri[(j + 1) % 3];
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert_eq!(area, 16.);
        assert!(edges.values().all(|&n| n == 1 || n == 2));
        assert_eq!(edges.values().filter(|&&n| n == 1).count(), 32);
    }
}
#[test]
fn neighbors_match_at_all_level_pairs() {
    let m = map();
    let a = m.chunk([0, 0], 8).unwrap();
    for index in [[1, 0], [0, 1]] {
        let b = m.chunk(index, 8).unwrap();
        for left in 0..=3 {
            let ga = a.geometry(left).unwrap();
            for right in 0..=3 {
                let gb = b.geometry(right).unwrap();
                for k in 0..=8 {
                    let t = k as f32 / 16.;
                    let uv = if index[0] == 1 {
                        Vector2::new(0.5, t)
                    } else {
                        Vector2::new(t, 0.5)
                    };
                    let va = ga.vertices().iter().find(|v| v.uv == uv).unwrap();
                    let vb = gb.vertices().iter().find(|v| v.uv == uv).unwrap();
                    assert_eq!(va.position + a.origin(), vb.position + b.origin());
                    assert_eq!(va.normal, vb.normal);
                    assert_eq!(va.tangent, vb.tangent);
                    assert!(va.normal.dot(va.tangent.xyz()).abs() < 1e-5);
                }
            }
        }
    }
}
#[test]
fn slope_and_uv_have_consistent_orientation() {
    let map = HeightMap::new(5, 3, 2., (0..15).map(|i| (i % 5) as f32 * 2.).collect()).unwrap();
    let chunk = map.chunk([1, 0], 2).unwrap();
    assert_eq!(chunk.elevation_range(), [4., 8.]);
    for v in chunk.geometry(0).unwrap().vertices() {
        assert!(
            v.normal
                .approx_eq(Vector3::new(-1., 1., 0.).normalized(), 1e-6)
        );
        assert!(v.normal.cross(v.tangent.xyz()).approx_eq(-Vector3::Z, 1e-6));
    }
}
