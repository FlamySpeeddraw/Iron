use super::{Scene, SceneThreadingConfig};

#[test]
fn threading_disabled_by_default() {
    let scene = Scene::new();

    assert!(!scene.multithreading_enabled());
    assert_eq!(scene.worker_count(), 0);
}

#[test]
fn enable_scene_threading() {
    let mut scene = Scene::new();

    scene
        .enable_multithreading(SceneThreadingConfig {
            worker_count: 2,
            ..Default::default()
        })
        .unwrap();

    assert!(scene.multithreading_enabled());
    assert_eq!(scene.worker_count(), 2);
}

#[test]
fn disable_scene_threading() {
    let mut scene = Scene::new();

    scene
        .enable_multithreading(SceneThreadingConfig {
            worker_count: 2,
            ..Default::default()
        })
        .unwrap();

    scene.disable_multithreading();

    assert!(!scene.multithreading_enabled());
    assert_eq!(scene.worker_count(), 0);
}

#[test]
fn invalid_threading_configuration() {
    let mut scene = Scene::new();

    let result = scene.enable_multithreading(SceneThreadingConfig {
        worker_count: 0,
        ..Default::default()
    });

    assert!(result.is_err());
    assert!(!scene.multithreading_enabled());
}

#[test]
fn invalid_configuration_preserves_existing_pool() {
    let mut scene = Scene::new();

    scene
        .enable_multithreading(SceneThreadingConfig {
            worker_count: 2,
            ..Default::default()
        })
        .unwrap();

    let result = scene.enable_multithreading(SceneThreadingConfig {
        worker_count: 0,
        ..Default::default()
    });

    assert!(result.is_err());
    assert_eq!(scene.worker_count(), 2);
}

#[test]
fn empty_parallel_scene() {
    let mut scene = Scene::new();

    scene
        .enable_multithreading(SceneThreadingConfig {
            worker_count: 2,
            minimum_transform_items: 0,
            ..Default::default()
        })
        .unwrap();

    assert!(scene.update_world_transforms().is_ok());
}

#[test]
fn parallel_transform_threshold() {
    let mut scene = Scene::new();

    scene
        .enable_multithreading(SceneThreadingConfig {
            worker_count: 2,
            minimum_transform_items: 100,
            ..Default::default()
        })
        .unwrap();

    let threading = scene.threading().unwrap();

    assert!(!threading.should_parallelize_transforms(99));
    assert!(threading.should_parallelize_transforms(100));
}

#[test]
fn parallel_render_queue_threshold() {
    let mut scene = Scene::new();

    scene
        .enable_multithreading(SceneThreadingConfig {
            worker_count: 2,
            minimum_render_items: 100,
            ..Default::default()
        })
        .unwrap();

    let threading = scene.threading().unwrap();

    assert!(!threading.should_parallelize_render_queue(99));
    assert!(threading.should_parallelize_render_queue(100));
}
