use super::*;
use engine::{AssetArchive, AssetEntry, AssetResource, ComponentScene, PlaybackMode, SkeletonPose};

pub fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let mut archive = AssetArchive::default();
    archive.insert(AssetEntry::new(
        "triangle",
        AssetResource::model(include_bytes!("../assets/animated_triangle.gltf").to_vec())?,
    ))?;
    let restored = AssetArchive::from_binary(&archive.to_binary()?)?;
    let AssetResource::Model(source) = &restored.get("triangle").unwrap().resource else {
        panic!("Expected model")
    };
    let model = source.model();
    let image = &model.images()[model.textures()[0].image];
    let id = image.upload(gpu)?;
    let mut pixels = vec![0; image.pixels().len()];
    let result = gpu.read_texture_rgba8(id, &mut pixels);
    gpu.destroy_texture(id)?;
    result?;
    assert_eq!(pixels, image.pixels());
    let mut scene = ComponentScene::new();
    scene.scene.shadows = false;
    let instance = model.instantiate(&mut scene, None, 0)?;
    let meshes = model.meshes().collect::<Vec<_>>();
    let mut renderer =
        SceneRenderer::from_meshes(gpu, &meshes, meshes.len(), DrawMode::GpuDriven, None)?;
    let mut pose = SkeletonPose::new(model.skeleton());
    let mut samples = Vec::new();
    for time in [0., 1., 0.] {
        model.animations()[0]
            .clip
            .sample(time, PlaybackMode::Once, &mut pose)?;
        scene.apply_pose(&instance, &pose)?;
        model.update_deformations(&mut renderer, 0, &pose)?;
        renderer.update_components(gpu, &mut scene)?;
        samples.push(gpu.submit_sample()?.unwrap());
    }
    println!("glTF samples {samples:?}");
    assert!(samples[0][0] > samples[1][0]);
    assert_eq!(samples[0], samples[2]);
    gpu.release()
}
