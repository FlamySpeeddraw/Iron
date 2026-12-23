use super::*;

fn levels(a: f32, b: f32) -> Vec<LodLevel> {
    vec![
        LodLevel {
            mesh: 1,
            threshold: a,
        },
        LodLevel {
            mesh: 2,
            threshold: b,
        },
    ]
}

fn ranges() -> [[f32; 4]; 3] {
    [
        [0., f32::from_bits(36), 1., 0.],
        [f32::from_bits(36), f32::from_bits(12), 1.5, 0.],
        [f32::from_bits(48), f32::from_bits(3), 1., 0.],
    ]
}

#[test]
fn rejects_bad_chains() {
    for thresholds in [
        vec![],
        levels(10., 10.),
        levels(0., 2.),
        levels(f32::NAN, 1.),
        levels(10., 1.),
        levels(1., f32::INFINITY),
    ] {
        assert!(LodChain::new(LodMetric::Distance, thresholds, 0.).is_err());
    }
    for margin in [-0.1, 1., f32::NAN] {
        assert!(LodChain::new(LodMetric::Distance, levels(1., 2.), margin).is_err());
    }
    assert!(LodChain::new(LodMetric::ProjectedDiameter, levels(1., 2.), 0.).is_err());
    let mut duplicates = levels(1., 2.);
    duplicates[1].mesh = 1;
    assert!(LodChain::new(LodMetric::Distance, duplicates, 0.).is_err());
}

#[test]
fn hysteresis_works_both_ways_and_allows_teleports() {
    let d = LodChain::new(LodMetric::Distance, levels(10., 30.), 0.1).unwrap();
    assert_eq!(d.select(10., None), 1);
    assert_eq!(d.select(10.9, Some(0)), 0);
    assert_eq!(d.select(11., Some(0)), 1);
    assert_eq!(d.select(9.1, Some(1)), 1);
    assert_eq!(d.select(8.9, Some(1)), 0);
    assert_eq!(d.select(40., Some(0)), 2);
    assert_eq!(d.select(2., Some(2)), 0);
    let p = LodChain::new(LodMetric::ProjectedDiameter, levels(100., 40.), 0.1).unwrap();
    assert_eq!(p.select(95., None), 1);
    assert_eq!(p.select(95., Some(0)), 0);
    assert_eq!(p.select(89., Some(0)), 1);
    assert_eq!(p.select(109., Some(1)), 1);
    assert_eq!(p.select(111., Some(1)), 0);
}

#[test]
fn configuration_preserves_conservative_bounds_and_rejects_bad_meshes() {
    let mut meshes = ranges();
    let mut lod = LodSystem::default();
    let chain = LodChain::new(LodMetric::Distance, levels(10., 30.), 0.).unwrap();
    lod.configure(&mut meshes, 0, Some(chain.clone())).unwrap();
    assert_eq!(meshes[0][2], 1.5);
    assert!(lod.configure(&mut meshes, 1, Some(chain.clone())).is_err());
    let mut bad = chain;
    bad.levels[1].mesh = 3;
    assert!(lod.configure(&mut meshes, 0, Some(bad)).is_err());
    assert_eq!(meshes[0][2], 1.5);
    lod.configure(&mut meshes, 0, None).unwrap();
    assert_eq!(meshes, ranges());
}

#[test]
fn projected_pixels_follow_depth_scale_viewport_and_projection() {
    let mut meshes = ranges();
    let mut lod = LodSystem::default();
    lod.configure(
        &mut meshes,
        0,
        Some(LodChain::new(LodMetric::ProjectedDiameter, levels(120., 60.), 0.).unwrap()),
    )
    .unwrap();
    let perspective = Camera::perspective(std::f32::consts::FRAC_PI_2, 1., 0.1, 500.).unwrap();
    let ortho = Camera::orthographic(20., 1., 0.1, 500.).unwrap();
    for (camera, height, depth, radius, level) in [
        (&perspective, 1000, 10., 1., 1),
        (&perspective, 1000, 10., 2., 0),
        (&perspective, 500, 10., 1., 2),
        (&perspective, 1000, 0., 1., 0),
        (&ortho, 1000, 2., 1., 1),
        (&ortho, 1000, 90., 1., 1),
    ] {
        let mut data = [[0.; 4]; 6];
        data[0] = [0., 0., -depth, radius];
        data[2] = meshes[0];
        lod.begin(camera, height, &[], 1)
            .unwrap()
            .apply(0, 0, &mut data, &meshes);
        lod.commit();
        assert_eq!(lod.level(Key::Instance(0)), Some(level));
        assert_eq!(data[2][..2], meshes[level][..2]);
    }
}

#[test]
fn entity_history_survives_reordering_and_failed_frames() {
    let mut scene = crate::ComponentScene::new();
    let a = scene.create_entity("A");
    let b = scene.create_entity("B");
    let mut meshes = ranges();
    let mut lod = LodSystem::default();
    lod.configure(
        &mut meshes,
        0,
        Some(LodChain::new(LodMetric::Distance, levels(10., 30.), 0.1).unwrap()),
    )
    .unwrap();
    for (ids, depths, commit) in [
        ([a, b], [8., 13.], true),
        ([a, b], [40., 2.], false),
        ([b, a], [10., 10.], true),
    ] {
        let mut frame = lod.begin(&Camera::default(), 720, &ids, 0).unwrap();
        for (i, d) in depths.into_iter().enumerate() {
            let mut data = [[0.; 4]; 6];
            data[0] = [0., 0., -d, 1.];
            frame.apply(i, 0, &mut data, &meshes);
        }
        if commit {
            lod.commit();
        }
        assert_eq!(lod.level(Key::Entity(a)), Some(0));
        assert_eq!(lod.level(Key::Entity(b)), Some(1));
    }
}
