#![cfg(feature = "vulkan")]

use engine::{AssetArchive, AssetResource, OfflineProcessor, SampledFormat, SampledTexture};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Workspace(PathBuf);
impl Workspace {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("iron-offline-{}-{name}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn processor(&self) -> OfflineProcessor {
        OfflineProcessor::new(self.path("out")).unwrap()
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn png(path: &Path, color: [u8; 4]) {
    image::save_buffer(path, &color.repeat(35), 7, 5, image::ColorType::Rgba8).unwrap()
}

#[test]
fn command_processes_a_batch_and_reuses_cached_results() {
    let root = Workspace::new("batch");
    let texture = root.path("paint.png");
    png(&texture, [255, 0, 0, 128]);
    let obj = root.path("quad.obj");
    fs::write(
        &obj,
        "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nvn 0 0 1\nf 1//1 2//1 3//1\nf 1//1 3//1 4//1\n",
    )
    .unwrap();
    let material = root.path("paint.material.json");
    fs::write(
        &material,
        r#"{"albedo":[1,0,0],"metallic":0.1,"roughness":0.4,"emission":0}"#,
    )
    .unwrap();
    for status in ["built", "cached"] {
        let result = Command::new(env!("CARGO_BIN_EXE_iron-assets"))
            .arg(root.path("out"))
            .args([&texture, &obj, &material])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&result.stdout)
                .lines()
                .filter(|line| line.starts_with(status))
                .count(),
            3
        );
    }
    let processor = root.processor();
    let artifact = processor.process(&texture).unwrap();
    let image = SampledTexture::load(&artifact.output).unwrap();
    assert_eq!(image.format(), SampledFormat::Bc3);
    assert_eq!(image.levels(), 3);
    let mesh = AssetArchive::load_binary(processor.process(&obj).unwrap().output).unwrap();
    let AssetResource::Mesh(mesh) = &mesh.get("quad.obj").unwrap().resource else {
        panic!()
    };
    assert_eq!(mesh.vertices().len(), 4);
    assert_eq!(mesh.indices().len(), 6);
    let paint = AssetArchive::load_binary(processor.process(&material).unwrap().output).unwrap();
    assert!(matches!(
        paint.get("paint.material.json").unwrap().resource,
        AssetResource::Material(_)
    ));
    let mut bytes = fs::read(&artifact.output).unwrap();
    bytes[20] ^= 1;
    fs::write(&artifact.output, bytes).unwrap();
    assert!(!processor.process(&texture).unwrap().cached);
    assert!(SampledTexture::load(&artifact.output).is_ok());
}

#[test]
fn shader_dependencies_and_failed_rebuild() {
    let root = Workspace::new("shader");
    let processor = root.processor();
    let shader = root.path("color.wgsl");
    let common = root.path("common.wgsl");
    let value = root.path("value.wgsl");
    fs::write(&shader,"#include \"common.wgsl\"\n@fragment fn main()->@location(0) vec4<f32>{return vec4<f32>(V);}").unwrap();
    fs::write(&common, "#include \"value.wgsl\"").unwrap();
    fs::write(&value, "const V=1.;").unwrap();
    let artifact = processor.process(&shader).unwrap();
    let metadata: serde_json::Value =
        serde_json::from_slice(&fs::read(&artifact.metadata).unwrap()).unwrap();
    assert_eq!(metadata["inputs"].as_object().unwrap().len(), 3);
    assert_eq!(metadata["details"]["stages"][0], "Fragment");
    assert!(processor.process(&shader).unwrap().cached);
    fs::write(&value, "const V=0.;").unwrap();
    assert!(!processor.process(&shader).unwrap().cached);
    let good = fs::read_to_string(&artifact.output).unwrap();
    assert!(good.starts_with("const V=0.;"));
    for invalid in ["const V=;", "#include \"common.wgsl\""] {
        fs::write(&value, invalid).unwrap();
        assert!(processor.process(&shader).is_err());
        assert_eq!(fs::read_to_string(&artifact.output).unwrap(), good);
    }
    fs::write(&value, "const V=0.;").unwrap();
    assert!(processor.process(&shader).unwrap().cached);
    let other = root.path("other");
    fs::create_dir(&other).unwrap();
    fs::copy(&shader, other.join("color.wgsl")).unwrap();
    assert!(
        processor
            .process(other.join("color.wgsl"))
            .unwrap_err()
            .0
            .contains("reserved")
    );
}

#[test]
fn model_tracks_external_resources_and_is_self_contained() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let root = Workspace::new("model");
    let processor = root.processor();
    let file = root.path("triangle.gltf");
    let buffer = root.path("mesh data.bin");
    let image = root.path("external.png");
    let mut doc: serde_json::Value =
        serde_json::from_str(include_str!("../examples/assets/animated_triangle.gltf")).unwrap();
    let uri = doc["buffers"][0]["uri"].as_str().unwrap();
    fs::write(
        &buffer,
        STANDARD.decode(uri.split_once(',').unwrap().1).unwrap(),
    )
    .unwrap();
    doc["buffers"][0]["uri"] = "mesh%20data.bin".into();
    doc["images"][0] = serde_json::json!({"uri":"external.png"});
    fs::write(&file, serde_json::to_vec(&doc).unwrap()).unwrap();
    png(&image, [255, 0, 0, 255]);
    let artifact = processor.process(&file).unwrap();
    assert!(processor.process(&file).unwrap().cached);
    png(&image, [0, 255, 0, 255]);
    assert!(!processor.process(&file).unwrap().cached);
    fs::remove_file(buffer).unwrap();
    assert!(processor.process(&file).is_err());
    fs::remove_file(image).unwrap();
    fs::remove_file(file).unwrap();
    let archive = AssetArchive::load_binary(artifact.output).unwrap();
    let AssetResource::Model(source) = &archive.get("triangle.gltf").unwrap().resource else {
        panic!()
    };
    assert_eq!(source.model().animations().len(), 1);
    assert_eq!(&source.model().images()[0].pixels()[..4], &[0, 255, 0, 255]);
}
