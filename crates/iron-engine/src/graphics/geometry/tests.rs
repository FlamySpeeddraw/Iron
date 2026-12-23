use super::*;
use crate::{Vector2, Vector3};

fn check(g: &Geometry) {
    for v in g.vertices() {
        let t = Vector3::new(v.tangent.x, v.tangent.y, v.tangent.z);
        assert!((v.normal.length() - 1.).abs() < 1e-5);
        assert!((t.length() - 1.).abs() < 1e-5);
        assert!(v.normal.dot(t).abs() < 1e-5);
        assert_eq!(v.tangent.w.abs(), 1.);
        assert!((0.0..=1.).contains(&v.uv.x) && (0.0..=1.).contains(&v.uv.y));
    }
    for tri in g.indices().as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| g.vertices()[i as usize]);
        let n = (b.position - a.position).cross(c.position - a.position);
        assert!(n.dot(a.normal + b.normal + c.normal) > 0.);
    }
}
#[test]
fn outward_primitives_have_orthonormal_frames() {
    let plane = Geometry::plane(2., 3., 5, 2).unwrap();
    assert_eq!(plane.triangle_count(), 20);
    assert_eq!(plane.vertices()[0].normal, Vector3::Y);
    let cube = Geometry::cuboid(Vector3::ONE).unwrap();
    assert_eq!(cube.vertices().len(), 24);
    assert_eq!(cube.triangle_count(), 12);
    let sphere = Geometry::uv_sphere(2., 12, 6).unwrap();
    assert_eq!(sphere.triangle_count(), 120);
    let torus = Geometry::torus(2., 0.4, 12, 8).unwrap();
    assert_eq!(torus.triangle_count(), 192);
    for g in [plane, cube, sphere, torus] {
        check(&g);
    }
}
#[test]
fn mirrored_uv_controls_handedness() {
    let mut b = MeshBuilder::new();
    b.add_vertex(Vector3::ZERO, Vector2::ZERO).unwrap();
    b.add_vertex(Vector3::X, Vector2::new(0., 1.)).unwrap();
    b.add_vertex(Vector3::Y, Vector2::new(1., 0.)).unwrap();
    b.add_triangle([0, 1, 2]).unwrap();
    let g = b.build().unwrap();
    check(&g);
    assert_eq!(g.vertices()[0].tangent.w, -1.);
}

#[test]
fn seams_share_frames_but_split_uvs() {
    let g = Geometry::uv_sphere(1., 8, 4).unwrap();
    for ring in g.vertices()[8..35].as_chunks::<9>().0 {
        let a = ring[0];
        let b = ring[8];
        assert_eq!(a.position, b.position);
        assert_eq!(a.normal, b.normal);
        assert_eq!(a.tangent, b.tangent);
        assert_eq!((a.uv.x, b.uv.x), (0., 1.));
    }
    check(&Geometry::uv_sphere(1., 3, 2).unwrap());
    let g = Geometry::torus(3., 1., 8, 6).unwrap();
    for i in 0..9 {
        let a = g.vertices()[i];
        let b = g.vertices()[54 + i];
        assert_eq!(a.position, b.position);
        assert_eq!(a.normal, b.normal);
        assert_eq!((a.uv.y, b.uv.y), (0., 1.));
    }
}
#[test]
fn parametric_surface_samples_each_grid_vertex_once() {
    let mut calls = 0;
    let g = Geometry::parametric(7, 3, |uv| {
        calls += 1;
        Vector3::new(uv.x, uv.y, uv.x * uv.y)
    })
    .unwrap();
    assert_eq!(calls, 32);
    assert_eq!(g.triangle_count(), 42);
    check(&g);
}
#[test]
fn invalid_topology_and_domains_are_rejected() {
    assert!(Geometry::uv_sphere(0., 3, 3).is_err());
    assert!(Geometry::torus(1., 2., 8, 8).is_err());
    assert!(Geometry::plane(1., 1., 0, 1).is_err());
    assert!(Geometry::plane(1., 1., u32::MAX, 2).is_err());
    assert!(Geometry::parametric(1, 1, |_| Vector3::ZERO).is_err());
    assert!(Geometry::cuboid(Vector3::new(1., f32::NAN, 1.)).is_err());
    let mut b = MeshBuilder::new();
    for p in [Vector3::ZERO, Vector3::X, Vector3::Y] {
        b.add_vertex(p, Vector2::ZERO).unwrap();
    }
    assert!(b.add_triangle([0, 1, 3]).is_err());
    assert!(b.add_triangle([0, 1, 2]).is_err());
    assert!(b.build().is_err());
}
