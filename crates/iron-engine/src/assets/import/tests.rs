use super::*;
use crate::{AssetManager, PlaybackMode, SkeletonPose};
use gltf::json::{Value, deserialize::from_slice, serialize::to_vec};
use std::{borrow::Cow, fs, sync::Arc};

const SAMPLE: &[u8] = include_bytes!("../../../examples/assets/animated_triangle.gltf");

fn split() -> (Value, Vec<u8>) {
    let mut doc: Value = from_slice(SAMPLE).unwrap();
    let uri = doc["buffers"][0]["uri"].take();
    let bytes = data::uri(None, uri.as_str().unwrap()).unwrap();
    doc["buffers"][0].as_object_mut().unwrap().remove("uri");
    (doc, bytes)
}

#[test]
fn gltf_and_glb_preserve_skin_material_and_independent_channels() {
    let (doc, bytes) = split();
    let glb = gltf::binary::Glb {
        header: gltf::binary::Header {
            magic: *b"glTF",
            version: 2,
            length: 0,
        },
        json: Cow::Owned(to_vec(&doc).unwrap()),
        bin: Some(Cow::Owned(bytes)),
    }
    .to_vec()
    .unwrap();
    for input in [SAMPLE, glb.as_slice()] {
        let model = ImportedModel::from_slice(input).unwrap();
        assert_eq!(model.meshes().len(), 1);
        assert_eq!(model.skins()[0].joints[0].0, 2);
        let material = &model.materials()[0];
        assert_eq!(material.metallic, 0.2);
        assert_eq!(material.base_color_map.unwrap().texture, 0);
        assert_eq!(&model.images()[0].pixels()[..4], &[255, 128, 64, 255]);
        let mut pose = SkeletonPose::new(model.skeleton());
        for (t, x, y) in [(0.25, 1.5, 1.), (0.5, 2., 1.25), (1., 3., 1.)] {
            model.animations()[0]
                .clip
                .sample(t, PlaybackMode::Once, &mut pose)
                .unwrap();
            let joint = pose.local_transforms()[2];
            assert_eq!((joint.position.x, joint.scale.y), (x, y));
        }
    }
}

#[test]
fn rejects_invalid_references_layout_and_channels() {
    for (pointer, value) in [
        ("/accessors/0/count", Value::from(4)),
        ("/meshes/0/primitives/0/attributes/POSITION", 99.into()),
        ("/animations/0/channels/0/sampler", 99.into()),
        ("/animations/0/channels/0/target/node", 99.into()),
        ("/animations/0/samplers/0/input", 99.into()),
        ("/animations/0/channels/1/target/path", "translation".into()),
        ("/textures/0/source", 99.into()),
        ("/skins/0/joints/0", 99.into()),
        ("/bufferViews/0/byteOffset", 9999.into()),
        (
            "/buffers/0/uri",
            "data:application/octet-stream;base64,AA==".into(),
        ),
    ] {
        let mut doc: Value = from_slice(SAMPLE).unwrap();
        *doc.pointer_mut(pointer).unwrap() = value;
        assert!(
            ImportedModel::from_slice(&to_vec(&doc).unwrap()).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn external_resources_and_weak_cache() {
    let (mut doc, bytes) = split();
    let dir = std::env::temp_dir().join(format!("iron-import-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("triangle.gltf");
    let bin = dir.join("data buffer.bin");
    let png = dir.join("texture.png");
    let offset = doc["bufferViews"].as_array().unwrap().last().unwrap()["byteOffset"]
        .as_u64()
        .unwrap() as usize;
    fs::write(&png, &bytes[offset..]).unwrap();
    fs::write(&bin, bytes).unwrap();
    doc["buffers"][0]["uri"] = "data%20buffer.bin".into();
    doc["images"][0] = serde_json::json!({"uri":"texture.png"});
    fs::write(&file, to_vec(&doc).unwrap()).unwrap();
    let source = crate::ModelSource::load(&file).unwrap();
    let mut assets = AssetManager::default();
    let model = assets.load_model(&file).unwrap();
    let texture = assets.load_texture(&png).unwrap();
    assert!(Arc::ptr_eq(&model, &assets.load_model(&file).unwrap()));
    assert!(Arc::ptr_eq(&texture, &assets.load_texture(&png).unwrap()));
    assert_eq!(texture.pixels(), model.images()[0].pixels());
    assert_eq!(assets.statistics().total_assets(), 2);
    assert_eq!(model.external_files().len(), 2);
    let jobs = crate::JobSystem::new(1).unwrap();
    let mut hot = crate::HotAsset::<ImportedModel>::load(&file).unwrap();
    hot.set_interval(std::time::Duration::ZERO);
    let png_path = png.canonicalize().unwrap();
    let model_path = file.canonicalize().unwrap();
    image::save_buffer(&png, &[42, 55, 80, 255], 1, 1, image::ColorType::Rgba8).unwrap();
    assert_eq!(
        assets.invalidate_file(&png).unwrap(),
        [png_path, model_path.clone()]
    );
    assert!(!hot.poll(&jobs, |_| Ok(())).unwrap());
    jobs.wait_idle();
    assert!(hot.poll(&jobs, |_| Ok(())).unwrap());
    assert_eq!(hot.value().images()[0].pixels(), [42, 55, 80, 255]);
    let updated = assets.load_model(&file).unwrap();
    let replacement = assets.load_texture(&png).unwrap();
    assert!(!Arc::ptr_eq(&model, &updated));
    assert!(!Arc::ptr_eq(&replacement, &texture));
    assert_eq!(updated.images()[0].pixels(), [42, 55, 80, 255]);
    assert_eq!(texture.pixels(), model.images()[0].pixels());
    let canonical = bin.canonicalize().unwrap();
    fs::remove_file(&bin).unwrap();
    assert_eq!(
        assets.invalidate_file(&bin).unwrap(),
        [canonical, model_path]
    );
    assert!(assets.load_model(&file).is_err());
    assert!(!hot.poll(&jobs, |_| Ok(())).unwrap());
    jobs.wait_idle();
    assert!(hot.poll(&jobs, |_| Ok(())).is_err());
    assert_eq!(hot.value().images()[0].pixels(), [42, 55, 80, 255]);
    assert!(Arc::ptr_eq(
        &replacement,
        &assets.load_texture(&png).unwrap()
    ));
    drop((model, texture, updated, replacement));
    assets.prune();
    assert!(assets.statistics().is_empty());
    assert!(data::uri(Some(&dir), "%2E%2E/file.bin").is_err());
    for path in [file, png] {
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(dir).unwrap();
    let restored = ImportedModel::from_slice(source.bytes()).unwrap();
    assert_eq!(
        restored.images()[0].pixels(),
        source.model().images()[0].pixels()
    );
}
