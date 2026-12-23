use super::*;
use crate::{Vector2, Vector3};

fn faces(g: &Geometry) -> Vec<[[u32; 12]; 3]> {
    let mut faces: Vec<_> = g
        .indices()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| tri.map(|i| g.vertices()[i as usize].packed().map(f32::to_bits)))
        .collect();
    faces.sort_unstable();
    faces
}
#[test]
fn optimization_preserves_oriented_faces_and_seams() {
    let g = Geometry::uv_sphere(2., 40, 24).unwrap();
    let optimized = g.optimized();
    assert_eq!(faces(&g), faces(&optimized));
    assert_eq!(optimized.vertices().len(), g.vertices().len());
    assert!(optimized.statistics().simulated_transforms < g.statistics().simulated_transforms);
    for (i, &id) in optimized.indices().iter().take(3).enumerate() {
        assert_eq!(i, id as usize);
    }
}
#[test]
fn identical_vertices_merge_without_losing_uvs() {
    let mut b = MeshBuilder::new();
    for _ in 0..2 {
        let a = b.add_vertex(Vector3::ZERO, Vector2::ZERO).unwrap();
        b.add_vertex(Vector3::X, Vector2::new(1., 0.)).unwrap();
        b.add_vertex(Vector3::Y, Vector2::new(0., 1.)).unwrap();
        b.add_triangle([a, a + 1, a + 2]).unwrap();
    }
    let g = b.build().unwrap().optimized();
    assert_eq!(g.vertices().len(), 3);
    assert_eq!(g.indices(), [0, 1, 2, 0, 1, 2]);
}
#[test]
fn simplification_locks_boundary_and_compacts_vertices() {
    let g = Geometry::plane(10., 10., 16, 16).unwrap();
    assert!(g.simplified(0, 0.1, false).is_err());
    assert!(g.simplified(128, f32::NAN, false).is_err());
    let (lod, error) = g.simplified(128, 0.1, true).unwrap();
    assert!(error <= 0.1);
    assert!(lod.triangle_count() <= 128);
    assert!(lod.vertices().len() < g.vertices().len());
    assert_eq!(
        lod.vertices()
            .iter()
            .filter(|v| v.position.x.abs() == 5. || v.position.z.abs() == 5.)
            .count(),
        64
    );
}
#[test]
fn codec_round_trip_preserves_exact_attribute_bits_and_indices() {
    let g = Geometry::torus(4., 1., 48, 24).unwrap().optimized();
    let compressed = g.compress().unwrap();
    assert!(compressed.encoded_bytes() < g.vertices().len() * 48 + g.indices().len() * 4);
    let decoded = compressed.decode().unwrap();
    assert_eq!(g.indices(), decoded.indices());
    assert_eq!(faces(&g), faces(&decoded));
}
#[test]
fn meshlet_indices_cover_all_triangles() {
    let g = Geometry::uv_sphere(1., 24, 12).unwrap().optimized();
    let mut triangles = Vec::new();
    for m in g.meshlets().iter() {
        assert!(m.vertices.len() <= 64 && m.triangles.len() <= 124);
        for tri in m.triangles {
            triangles.push(tri.map(|local| m.vertices[local as usize]));
        }
    }
    triangles.sort_unstable();
    let mut original = g.indices().as_chunks::<3>().0.to_vec();
    original.sort_unstable();
    assert_eq!(triangles, original);
}
