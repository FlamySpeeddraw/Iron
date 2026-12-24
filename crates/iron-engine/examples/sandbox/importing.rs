use super::*;
use engine::{
    AssetArchive, AssetResource, ComponentScene, OfflineProcessor, PlaybackMode, SkeletonPose,
};

pub fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    check_compression(gpu)?;
    let directory =
        std::env::temp_dir().join(format!("iron-import-processed-{}", std::process::id()));
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples/assets/animated_triangle.gltf");
    let result = OfflineProcessor::new(&directory)?.process(source)?;
    let restored = AssetArchive::load_binary(&result.output)?;
    for path in [result.output, result.metadata] {
        std::fs::remove_file(path).map_err(|e| BackendError(e.to_string()))?;
    }
    std::fs::remove_dir(directory).map_err(|e| BackendError(e.to_string()))?;
    let AssetResource::Model(source) = &restored.get("animated_triangle.gltf").unwrap().resource
    else {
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
    super::markers::check(gpu, samples[2])?;
    gpu.release()
}

pub(super) fn texture_program() -> engine::backend::FrameProgram<'static> {
    engine::backend::FrameProgram {
        compute: "@compute @workgroup_size(1) fn main() {}",
        vertex: "@vertex fn main(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32>{
            return vec4<f32>(f32((i<<1u)&2u)*2.-1.,f32(i&2u)*2.-1.,0.5,1.);
        }",
        fragment: "@group(0) @binding(2) var tex:texture_2d<f32>;
        @fragment fn main()->@location(0) vec4<f32>{return textureLoad(tex,vec2<i32>(0),3);}",
        image_size: [8, 8],
        buffer_bytes: 16,
        workgroups: [1; 3],
    }
}

fn check_compression(gpu: &mut VulkanBackend) -> EngineResult<()> {
    gpu.prepare(&texture_program())?;
    for color in [[255, 0, 0, 255], [0, 255, 0, 128]] {
        let texture = engine::TextureAsset::from_rgba8([9, 8], color.repeat(72))?.compress(true)?;
        println!(
            "Sampled {:?}, native support {}",
            texture.format(),
            gpu.supports_sampled_texture(&texture)
        );
        let decoded = texture.decompress()?;
        let mut reference = None;
        for source in [&decoded, &texture] {
            let before = gpu.device().resource_statistics().estimated_gpu_bytes;
            let id = source.upload(gpu)?;
            let expected = if gpu.supports_sampled_texture(source) {
                source
            } else {
                &decoded
            };
            assert_eq!(
                gpu.device().resource_statistics().estimated_gpu_bytes - before,
                expected.data().len() as u64
            );
            gpu.bind_sampled_texture(Some(id))?;
            assert!(gpu.destroy_texture(id).is_err());
            assert!(gpu.swap_frame_texture(id).is_err());
            let pixel = gpu.submit_sample()?.unwrap();
            gpu.bind_sampled_texture(None)?;
            gpu.destroy_texture(id)?;
            assert!(pixel[0].max(pixel[1]).max(pixel[2]) > 200, "{pixel:?}");
            assert_eq!(*reference.get_or_insert(pixel), pixel);
        }
    }
    super::streaming::check(gpu)?;
    super::hot_reload::check(gpu)?;
    gpu.release()
}
