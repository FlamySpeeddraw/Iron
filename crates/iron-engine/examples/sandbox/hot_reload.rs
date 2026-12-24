use super::*;
use engine::{
    ComponentScene, HotAsset, ImportedModel, JobSystem, PlaybackMode, SampledTexture, SkeletonPose,
    TextureAsset, backend::ShaderSlot,
};
use std::{fs, path::Path, time::Duration};

fn cycle(jobs: &JobSystem, mut poll: impl FnMut() -> EngineResult<bool>) -> EngineResult<bool> {
    assert!(!poll()?);
    jobs.wait_idle();
    poll()
}

fn build(
    gpu: &mut dyn RendererBackend,
    model: &ImportedModel,
) -> EngineResult<(SceneRenderer, ComponentScene)> {
    let mut scene = ComponentScene::new();
    scene.scene.shadows = false;
    let instance = model.instantiate(&mut scene, None, 0)?;
    let meshes = model.meshes().collect::<Vec<_>>();
    let mut renderer =
        SceneRenderer::from_meshes(gpu, &meshes, meshes.len(), DrawMode::GpuDriven, None)?;
    let mut pose = SkeletonPose::new(model.skeleton());
    model.animations()[0]
        .clip
        .sample(0., PlaybackMode::Once, &mut pose)?;
    scene.apply_pose(&instance, &pose)?;
    model.update_deformations(&mut renderer, 0, &pose)?;
    renderer.update_components(gpu, &mut scene)?;
    Ok((renderer, scene))
}

fn write(path: &Path, data: impl AsRef<[u8]>) -> EngineResult<()> {
    fs::write(path, data).map_err(|e| BackendError(e.to_string()))
}

pub fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let jobs = JobSystem::new(1).map_err(|e| BackendError(e.to_string()))?;
    let root = std::env::temp_dir().join(format!("iron-hot-{}", std::process::id()));
    fs::create_dir_all(&root).map_err(|e| BackendError(e.to_string()))?;
    let image = root.join("color.irtx");
    let shader = root.join("color.wgsl");
    let gltf = root.join("triangle.gltf");
    let material = root.join("material.json");
    TextureAsset::from_rgba8([8, 8], [255, 0, 0, 255].repeat(64))?
        .compress(true)?
        .save(&image)?;
    let mut texture = HotAsset::<SampledTexture>::load(&image)?;
    texture.set_interval(Duration::ZERO);
    let id = texture.value().upload(gpu)?;
    if gpu.supports_debug_markers() {
        gpu.label_texture(id, "Reloadable albedo")?;
    }
    gpu.bind_sampled_texture(Some(id))?;
    let red = gpu.submit_sample()?.unwrap();
    let retained = gpu.retain_program()?;
    gpu.prepare(&super::importing::texture_program())?;
    gpu.bind_sampled_texture(Some(id))?;
    assert_eq!(gpu.submit_sample()?.unwrap(), red);
    TextureAsset::from_rgba8([16, 8], [0, 255, 0, 255].repeat(128))?
        .compress(true)?
        .save(&image)?;
    assert!(cycle(&jobs, || texture.poll_texture(&jobs, gpu, id))?);
    let green = gpu.submit_sample()?.unwrap();
    assert_ne!(red, green);
    gpu.select_program(retained)?;
    assert_eq!(gpu.submit_sample()?.unwrap(), green);
    assert_eq!(texture.value().size(), [16, 8]);
    let initial = super::importing::texture_program().fragment;
    write(&shader, initial)?;
    let mut source = HotAsset::<String>::load(&shader)?;
    source.set_interval(Duration::ZERO);
    write(&shader, "invalid")?;
    assert!(
        cycle(&jobs, || source.poll_shader(
            &jobs,
            gpu,
            ShaderSlot::Fragment
        ))
        .is_err()
    );
    assert_eq!(source.value(), initial);
    assert_eq!(gpu.submit_sample()?.unwrap(), green);
    write(&shader, initial.replace(",3);", ",3).grba;"))?;
    assert!(cycle(&jobs, || source.poll_shader(
        &jobs,
        gpu,
        ShaderSlot::Fragment
    ))?);
    assert_eq!(gpu.submit_sample()?.unwrap(), red);
    assert_eq!(gpu.retained_program(), Some(retained));
    gpu.bind_sampled_texture(None)?;
    gpu.destroy_texture(id)?;
    gpu.destroy_program(retained)?;

    let original = include_str!("../assets/animated_triangle.gltf");
    write(&gltf, original)?;
    let mut model = HotAsset::<ImportedModel>::load(&gltf)?;
    model.set_interval(Duration::ZERO);
    let mut state = build(gpu, model.value())?;
    let before = gpu.submit_sample()?.unwrap();
    write(&gltf, original.replace("0.32", "0.94"))?;
    let failed = cycle(&jobs, || {
        model.poll_program(&jobs, gpu, &mut state, |backend, candidate| {
            build(backend, candidate)?;
            Err(BackendError("Rejected scene".into()))
        })
    });
    assert_eq!(failed.unwrap_err().0, "Rejected scene");
    assert_eq!(gpu.submit_sample()?.unwrap(), before);
    assert!(cycle(&jobs, || model.poll_program(&jobs, gpu, &mut state, build))?);
    let after = gpu.submit_sample()?.unwrap();
    assert_ne!(before, after);
    let (renderer, scene) = &mut state;
    let entity = scene.entities().find(|e| e.model().is_some()).unwrap().id();
    let mut value = scene.entity(entity).unwrap().model().unwrap().material;
    write(&material, serde_json::to_vec(&value).unwrap())?;
    let mut paint = HotAsset::<Material>::load(&material)?;
    paint.set_interval(Duration::ZERO);
    value.albedo = [0., 0., 1.];
    write(&material, serde_json::to_vec(&value).unwrap())?;
    assert!(cycle(&jobs, || paint.poll(&jobs, |new| {
        scene
            .entity_mut(entity)
            .unwrap()
            .model_mut()
            .unwrap()
            .material = *new;
        Ok(())
    }))?);
    renderer.update_components(gpu, scene)?;
    assert_ne!(gpu.submit_sample()?.unwrap(), after);
    for path in [image, shader, gltf, material] {
        fs::remove_file(path).map_err(|e| BackendError(e.to_string()))?
    }
    fs::remove_dir(root).map_err(|e| BackendError(e.to_string()))?;
    Ok(())
}
