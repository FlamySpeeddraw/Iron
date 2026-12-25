use super::*;
use crate::{FrustumCuller, Matrix4, Quaternion, Transform, Vector3};
use std::sync::Arc;

fn pool() -> SceneThreading {
    SceneThreading::new(SceneThreadingConfig {
        worker_count: 3,
        minimum_transform_items: 3,
        minimum_render_items: 3,
        ..Default::default()
    })
    .unwrap()
}

fn material() -> Material {
    Material {
        albedo: [1., 0.4, 0.2],
        metallic: 0.2,
        roughness: 0.3,
        emission: 0.,
    }
}

#[test]
fn parallel_hierarchy_preserves_depth_first_order() {
    let mut scene = ComponentScene::new();
    for x in 0..5 {
        let parent = scene.create_entity("parent");
        scene
            .set_transform(
                parent,
                Transform::new(
                    Vector3::new(x as f32, 0., 0.),
                    Quaternion::from_rotation_y(0.7),
                    Vector3::ONE * 2.,
                ),
            )
            .unwrap();
        for z in 0..11 {
            let child = scene.create_entity("child");
            scene.set_parent(child, Some(parent)).unwrap();
            scene
                .set_transform(
                    child,
                    Transform::from_position(Vector3::new(0., 0., z as f32)),
                )
                .unwrap();
            scene
                .entity_mut(child)
                .unwrap()
                .set_model(ModelComponent::new(z, material()));
        }
        scene.entity_mut(parent).unwrap().set_enabled(x != 2);
    }
    let snapshot = |s: &ComponentScene| {
        s.models
            .iter()
            .map(|(model, world)| (model.mesh, *world))
            .collect::<Vec<_>>()
    };
    scene.update_world_transforms().unwrap();
    let expected = snapshot(&scene);
    assert_eq!(expected.len(), 44);
    assert_eq!(scene.parallel_transform_count(), 0);
    scene.update_world_transforms_parallel(&pool()).unwrap();
    assert_eq!(scene.parallel_transform_count(), 60);
    assert_eq!(snapshot(&scene), expected);
}

#[test]
fn dispatch_thresholds_and_errors() {
    assert!(
        SceneThreading::new(SceneThreadingConfig {
            worker_count: 0,
            ..Default::default()
        })
        .is_err()
    );
    let threading = pool();
    assert!(threading.render_jobs(2).is_none());
    assert!(threading.render_jobs(3).is_some());
    let mut scene = ComponentScene::new();
    for _ in 0..2 {
        scene.create_entity("valid");
    }
    scene.update_world_transforms_parallel(&threading).unwrap();
    assert_eq!(scene.parallel_transform_count(), 0);
    let id = scene.create_entity("invalid");
    scene
        .set_transform(id, Transform::from_position(Vector3::new(f32::NAN, 0., 0.)))
        .unwrap();
    assert!(scene.update_world_transforms_parallel(&threading).is_err());
    scene.destroy_entity(id).unwrap();
    scene.update_world_transforms_parallel(&threading).unwrap();
}

#[test]
fn parallel_packing_and_visibility_match_serial() {
    let threading = pool();
    let meshes: Arc<[[f32; 4]]> = Arc::from([[0., f32::from_bits(3), 1., 0.]]);
    let instances = [Instance {
        mesh: 0,
        material: material(),
        position: [100., 0., 0.],
        scale: 1.,
        yaw: 0.,
    }];
    let mut models = vec![(ModelComponent::new(0, material()), Matrix4::IDENTITY); 1025];
    let culler = FrustumCuller::new(&Scene::default().camera).unwrap();
    let mut serial = Vec::new();
    let mut parallel = Vec::new();
    let jobs = threading.render_jobs(models.len());
    let a = preparation::prepare(
        &mut serial,
        &meshes,
        &instances,
        &models,
        None,
        Some(culler),
        None,
    )
    .unwrap();
    let b = preparation::prepare(
        &mut parallel,
        &meshes,
        &instances,
        &models,
        jobs,
        Some(culler),
        None,
    )
    .unwrap();
    assert_eq!(serial, parallel);
    assert_eq!(a.cpu_culled, 1);
    assert_eq!(b.cpu_culled, 1);
    assert_eq!(b.parallel_models, 1026);
    assert_eq!(u32::from_ne_bytes(parallel[1026 * 24]), 1);
    models[500].0.mesh = 1;
    assert!(
        preparation::prepare(
            &mut parallel,
            &meshes,
            &instances,
            &models,
            jobs,
            None,
            None
        )
        .is_err()
    );
    models[500].0.mesh = 0;
    parallel.clear();
    preparation::prepare(
        &mut parallel,
        &meshes,
        &instances,
        &models,
        jobs,
        Some(culler),
        None,
    )
    .unwrap();
    assert_eq!(serial, parallel);
}

#[test]
fn measure_scene_preparation() {
    let threading = pool();
    let mut scene = ComponentScene::new();
    let meshes: Arc<[[f32; 4]]> = Arc::from([[0., f32::from_bits(3), 1., 0.]]);
    for i in 0..4096 {
        let id = scene.create_entity("mesh");
        scene
            .set_transform(
                id,
                Transform::from_position(Vector3::new((i % 32) as f32, 0., 0.)),
            )
            .unwrap();
        scene
            .entity_mut(id)
            .unwrap()
            .set_model(ModelComponent::new(0, material()));
    }
    let mut words = Vec::new();
    let culler = FrustumCuller::new(&scene.scene.camera).unwrap();
    let mut times = [Vec::new(), Vec::new()];
    for _ in 0..13 {
        for (i, t) in [None, Some(&threading)].into_iter().enumerate() {
            words.clear();
            let start = std::time::Instant::now();
            scene.update_transforms(t).unwrap();
            let stats = preparation::prepare(
                &mut words,
                &meshes,
                &[],
                &scene.models,
                t.and_then(|pool| pool.render_jobs(scene.models.len())),
                Some(culler),
                None,
            )
            .unwrap();
            std::hint::black_box(&words);
            times[i].push(start.elapsed());
            assert_eq!(stats.models, 4096);
        }
    }
    for (name, mut samples) in ["serial", "parallel"].into_iter().zip(times) {
        samples.sort_unstable();
        println!("4096 models, {name}, median {:?}", samples[6]);
    }
}

#[test]
fn shared_instance_data_matches_independent_packing() {
    let meshes: Arc<[[f32; 4]]> = Arc::from([[0., 3., 1., 0.], [3., 6., 2., 0.]]);
    let base = Instance {
        mesh: 0,
        material: material(),
        position: [0.; 3],
        scale: 1.,
        yaw: 0.,
    };
    let mut instances = [base; 16];
    for (i, item) in instances.iter_mut().enumerate() {
        item.position = [i as f32, 0., -1.];
    }
    instances[3].yaw = -0.;
    instances[4].yaw = 0.3;
    instances[5].scale = 2.;
    instances[6].mesh = 1;
    instances[7].material.albedo[1] = 0.1;
    instances[8].material.metallic = 0.7;
    instances[9].material.roughness = 0.7;
    instances[10].material.emission = 0.5;
    let models = [(ModelComponent::new(1, material()), Matrix4::IDENTITY)];
    let threading = pool();
    let mut serial = Vec::new();
    let mut parallel = Vec::new();
    preparation::prepare(&mut serial, &meshes, &instances, &models, None, None, None).unwrap();
    let jobs = threading.render_jobs(instances.len()).unwrap();
    preparation::prepare(
        &mut parallel,
        &meshes,
        &instances,
        &models,
        Some(jobs),
        None,
        None,
    )
    .unwrap();
    assert_eq!(serial, parallel);
}

#[test]
fn shared_instance_data_rejects_non_finite_translations() {
    let meshes: Arc<[[f32; 4]]> = Arc::from([[0., 3., 1., 0.]]);
    let mut instances = [Instance {
        mesh: 0,
        material: material(),
        position: [0.; 3],
        scale: 1.,
        yaw: 0.,
    }; 2];
    instances[1].position[2] = f32::NAN;
    assert!(
        preparation::prepare(&mut Vec::new(), &meshes, &instances, &[], None, None, None).is_err()
    );
}
