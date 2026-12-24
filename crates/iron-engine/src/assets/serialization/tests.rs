use super::*;
use crate::{Material, Mesh, TextureAsset, Vertex};
use serde_json::json;

fn texture(id: &str) -> AssetEntry {
    AssetEntry::new(
        id,
        AssetResource::Texture(TextureAsset::from_rgba8([1, 1], vec![1, 2, 3, 255]).unwrap()),
    )
}

#[test]
fn round_trip_resources_metadata_and_dependencies() {
    let mut archive = AssetArchive::default();
    archive.insert(texture("color")).unwrap();
    let mut material = AssetEntry::new(
        "paint",
        AssetResource::Material(Material {
            albedo: [0.1, 0.2, 0.3],
            metallic: 0.25,
            roughness: 0.33,
            emission: 2.,
        }),
    );
    material.dependencies.push("color".into());
    material
        .metadata
        .insert("author".into(), "Ren\u{e9}".into());
    archive.insert(material).unwrap();
    let vertices = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]].map(|position| Vertex {
        position,
        normal: [0., 0., 1.],
    });
    let mesh = Mesh::from_indexed_vertices(vertices.to_vec(), vec![0, 1, 2])
        .unwrap()
        .with_occluder(true);
    let mut entry = AssetEntry::new("triangle", AssetResource::Mesh(mesh));
    entry.dependencies.push("paint".into());
    archive.insert(entry).unwrap();
    archive
        .insert(AssetEntry::new(
            "plain",
            AssetResource::Mesh(Mesh::new(vertices.to_vec()).unwrap()),
        ))
        .unwrap();
    let path = std::env::temp_dir().join(format!(
        "iron-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    archive.save(&path).unwrap();
    let loaded = AssetArchive::load(&path).unwrap();
    archive.save_binary(&path).unwrap();
    let binary = AssetArchive::load_binary(&path).unwrap();
    assert_eq!(loaded.to_json().unwrap(), binary.to_json().unwrap());
    assert_eq!(archive.to_binary().unwrap(), binary.to_binary().unwrap());
    std::fs::remove_file(path).unwrap();
    assert_eq!(archive.to_json().unwrap(), loaded.to_json().unwrap());
    assert_eq!(loaded.entries().len(), 4);
    let entry = loaded.get("paint").unwrap();
    assert_eq!(entry.metadata["author"], "Ren\u{e9}");
    assert_eq!(entry.dependencies, ["color"]);
    let AssetResource::Texture(t) = &loaded.get("color").unwrap().resource else {
        panic!()
    };
    assert_eq!(t.pixels(), [1, 2, 3, 255]);
    let AssetResource::Mesh(m) = &loaded.get("triangle").unwrap().resource else {
        panic!()
    };
    assert_eq!(m.indices(), [0, 1, 2]);
    assert!(m.static_occluder().unwrap());
}

#[test]
fn invalid_dependencies_do_not_change_archive() {
    let mut archive = AssetArchive::default();
    archive.insert(texture("a")).unwrap();
    assert!(archive.insert(texture("a")).is_err());
    for ids in [vec!["b"], vec!["missing"], vec!["a", "a"]] {
        let mut b = texture("b");
        b.dependencies = ids.into_iter().map(String::from).collect();
        assert!(archive.insert(b).is_err());
    }
    assert!(archive.get("b").is_none());
    assert_eq!(archive.entries().len(), 1);
}

#[test]
fn reads_v1_with_defaults_and_rejects_incompatible_documents() {
    let mut doc = json!({"format":"iron.assets","version":[1,0],"assets":[
        {"id":"white","resource":{"rgba8":{"size":[1,1],"pixels":"/////w=="}}}
    ]});
    let read = |doc: &serde_json::Value| AssetArchive::from_json(&serde_json::to_vec(doc).unwrap());
    assert!(
        read(&doc)
            .unwrap()
            .get("white")
            .unwrap()
            .metadata
            .is_empty()
    );
    for version in [[0, 1], [1, 1], [2, 0]] {
        doc["version"] = json!(version);
        assert!(read(&doc).is_err());
    }
    doc["version"] = json!([1, 0]);
    doc["format"] = json!("other");
    assert!(read(&doc).is_err());
    doc["format"] = json!("iron.assets");
    for invalid in [
        json!({"rgba8":{"size":[4294967295u32,4294967295u32],"pixels":"/////w=="}}),
        json!({"rgba8":{"size":[1,1],"pixels":"!?"}}),
        json!({"material":{"albedo":[1,1,1],"metallic":2,"roughness":0,"emission":0}}),
        json!({"mesh":{"vertices":[],"indices":[0,1,2]}}),
        json!({"gltf":{"source":"AAAA"}}),
        json!({"unknown":{}}),
    ] {
        doc["assets"][0]["resource"] = invalid;
        assert!(read(&doc).is_err());
    }
}

#[test]
fn animated_model_requires_complete_source() {
    let resource = AssetResource::model(
        include_bytes!("../../../examples/assets/animated_triangle.gltf").to_vec(),
    )
    .unwrap();
    let AssetResource::Model(source) = resource else {
        panic!()
    };
    let model = source.model();
    assert!(model.meshes().next().unwrap().static_occluder().is_err());
    let mut archive = AssetArchive::default();
    archive
        .insert(AssetEntry::new("rig", AssetResource::Model(source)))
        .unwrap();
    let loaded = AssetArchive::from_json(&archive.to_json().unwrap()).unwrap();
    let loaded = AssetArchive::from_binary(&loaded.to_binary().unwrap()).unwrap();
    let AssetResource::Model(source) = &loaded.get("rig").unwrap().resource else {
        panic!()
    };
    assert_eq!(source.model().animations().len(), 1);
    assert_eq!(source.model().skins()[0].joints[0].0, 2);
}

#[test]
fn binary_rejects_corruption_and_invalid_records() {
    let mut archive = AssetArchive::default();
    archive.insert(texture("a")).unwrap();
    let data = archive.to_binary().unwrap();
    assert_eq!(&data[..8], b"IRONASST");
    for end in 0..data.len() {
        assert!(AssetArchive::from_binary(&data[..end]).is_err());
    }
    for i in [0, 8, 12, 16, data.len() - 1] {
        let mut bytes = data.clone();
        bytes[i] ^= 1;
        assert!(AssetArchive::from_binary(&bytes).is_err());
    }
    for (offset, value) in [
        (20, 0),
        (24, u32::MAX),
        (28, 255),
        (37, 255),
        (38, 0),
        (46, u32::MAX),
    ] {
        let mut bytes = data.clone();
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        let crc = crc32fast::hash(&bytes[20..]);
        bytes[16..20].copy_from_slice(&crc.to_le_bytes());
        assert!(
            AssetArchive::from_binary(&bytes).is_err(),
            "offset {offset}"
        );
    }
}
