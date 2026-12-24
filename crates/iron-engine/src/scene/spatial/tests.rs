use super::*;
use crate::{Camera, ComponentScene, FrustumCuller};

const KINDS: [SpatialPartition; 2] = [SpatialPartition::Bvh, SpatialPartition::Octree];

fn packed(spheres: &[BoundingSphere]) -> Vec<[u8; 4]> {
    let mut words = vec![[0; 4]; 24 * spheres.len()];
    for (record, sphere) in words.as_chunks_mut::<24>().0.iter_mut().zip(spheres) {
        let c = sphere.center();
        record[..4].copy_from_slice(&[c.x, c.y, c.z, sphere.radius()].map(f32::to_ne_bytes));
    }
    words
}

fn sphere(x: f32, y: f32, z: f32, r: f32) -> BoundingSphere {
    BoundingSphere::new(Vector3::new(x, y, z), r).unwrap()
}

fn cloud() -> Vec<BoundingSphere> {
    (0..1000)
        .map(|i| {
            sphere(
                (i % 10) as f32 - 5.,
                (i / 10 % 10) as f32 - 5.,
                (i / 100) as f32 - 7.,
                (i % 7) as f32 * 0.13,
            )
        })
        .collect()
}

fn compare(index: &mut SpatialIndex, objects: &[BoundingSphere]) {
    let area = Aabb::from_center_extents(Vector3::new(1.5, 0., -2.), Vector3::splat(1.5)).unwrap();
    let ball = sphere(1., 2., -3., 2.5);
    let mut hits = Vec::new();
    let verify = |hits: &mut Vec<usize>, test: &dyn Fn(BoundingSphere) -> bool| {
        hits.sort_unstable();
        let expected = objects
            .iter()
            .enumerate()
            .filter_map(|(i, &s)| test(s).then_some(i))
            .collect::<Vec<_>>();
        assert_eq!(*hits, expected);
        hits.clear();
    };
    let slot = |object| match object {
        SpatialObject::Instance(i) => i,
        _ => unreachable!(),
    };
    index.query_sphere(ball, |o| hits.push(slot(o)));
    verify(&mut hits, &|s| s.intersects(ball));
    index.query_aabb(area, |o| hits.push(slot(o)));
    verify(&mut hits, &|s| s.intersects_aabb(area));
    for camera in [
        Camera::default(),
        Camera::orthographic(7., 1.5, 0.1, 100.).unwrap(),
    ] {
        let culler = FrustumCuller::new(&camera).unwrap();
        let f = culler.frustum();
        index.query_frustum(f, |o| hits.push(slot(o)));
        verify(&mut hits, &|s| f.intersects_sphere(s));
        let mut words = vec![];
        index.flags.fill(0);
        let rejected = index.cull(f, &mut words);
        let expected = objects
            .iter()
            .enumerate()
            .filter_map(|(i, &s)| f.intersects_sphere(s).then_some(i as u32))
            .collect::<Vec<_>>();
        let actual = words
            .as_chunks::<4>()
            .0
            .iter()
            .map(|record| u32::from_ne_bytes(record[0]))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert_eq!(actual.len() + rejected, objects.len());
    }
}

#[test]
fn queries_and_draw_order_match_brute_force_after_motion() {
    for kind in KINDS {
        let mut index = SpatialIndex::new(kind);
        let mut objects = cloud();
        index.update(&packed(&objects), &[]).unwrap();
        assert!(index.stats().rebuilt && index.stats().nodes > 1);
        compare(&mut index, &objects);
        index.update(&packed(&objects), &[]).unwrap();
        assert!(!index.stats().rebuilt && !index.stats().refitted);
        objects[155] = sphere(-0.2, 0., -6., 0.13);
        index.update(&packed(&objects), &[]).unwrap();
        assert!(index.stats().refitted);
        compare(&mut index, &objects);
        objects[155] = sphere(5000., 0., 0., 1.);
        index.update(&packed(&objects), &[]).unwrap();
        assert!(index.stats().rebuilt);
        compare(&mut index, &objects);
        objects.truncate(31);
        index.update(&packed(&objects), &[]).unwrap();
        assert!(index.stats().rebuilt);
        compare(&mut index, &objects);
        index.update(&[], &[]).unwrap();
        assert!(index.is_empty());
        compare(&mut index, &[]);
    }
}

#[test]
fn coincident_centers_and_entirely_rejected_groups() {
    for kind in KINDS {
        let mut index = SpatialIndex::new(kind);
        let words = packed(&vec![sphere(100., 0., -1., 0.); 512]);
        index.update(&words, &[]).unwrap();
        let mut count = 0;
        index.query_sphere(sphere(99., 0., -1., 1.), |_| count += 1);
        assert_eq!(count, 512);
        let f = FrustumCuller::new(&Camera::default()).unwrap();
        assert_eq!(index.cull(f.frustum(), &mut Vec::new()), 512);
        assert_eq!(index.stats().frustum_nodes, 1);
        assert_eq!(index.stats().frustum_objects, 0);
    }
}

#[test]
fn identities_change_even_if_bounds_do_not() {
    let mut scene = ComponentScene::new();
    let a = scene.create_entity("A");
    let b = scene.create_entity("B");
    let words = packed(&[
        sphere(-5., 0., 0., 1.),
        sphere(0., 0., 0., 1.),
        sphere(5., 0., 0., 1.),
    ]);
    for kind in KINDS {
        let mut index = SpatialIndex::new(kind);
        for ids in [[a, b], [b, a]] {
            index.update(&words, &ids).unwrap();
            let mut hits = Vec::new();
            index.query_sphere(sphere(0., 0., 0., 1.), |o| hits.push(o));
            assert_eq!(hits, [SpatialObject::Entity(ids[0])]);
            hits.clear();
            index.query_sphere(sphere(-5., 0., 0., 1.), |o| hits.push(o));
            assert_eq!(hits, [SpatialObject::Instance(0)]);
        }
    }
}

#[test]
fn invalid_bounds_are_rejected_and_recoverable() {
    let mut index = SpatialIndex::new(SpatialPartition::Bvh);
    let mut data = packed(&cloud());
    index.update(&data, &[]).unwrap();
    data[24] = f32::NAN.to_ne_bytes();
    assert!(index.update(&data, &[]).is_err());
    index.update(&packed(&cloud()), &[]).unwrap();
    assert!(index.stats().rebuilt);
}

#[test]
fn debug_bounds_follow_tree_depth_and_refits() -> EngineResult<()> {
    for kind in KINDS {
        let mut objects = cloud();
        let mut index = SpatialIndex::new(kind);
        let mut draw = crate::DebugDraw::default();
        for x in [-7., -8.] {
            objects[0] = sphere(x, -4., -3., 1.);
            index.update(&packed(&objects), &[])?;
            for (i, (key, sphere)) in index.bounding_spheres().enumerate() {
                assert_eq!(key, SpatialObject::Instance(i));
                assert_eq!(sphere, objects[i]);
            }
            draw.clear();
            index.draw_nodes(&mut draw, 0, Vector3::X);
            assert_eq!(draw.lines().len(), 12);
            assert_eq!(draw.lines()[0].start.x, x - 1.);
            draw.clear();
            index.draw_nodes(&mut draw, 1, Vector3::Y);
            assert_eq!(
                draw.lines().len(),
                12 * if kind == SpatialPartition::Bvh { 3 } else { 9 }
            );
            draw.clear();
            index.draw_nodes(&mut draw, u32::MAX, Vector3::Z);
            assert_eq!(draw.lines().len(), index.stats().nodes * 12);
        }
    }
    Ok(())
}
