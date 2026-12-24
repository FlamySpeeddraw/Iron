use super::{AssetArchive, AssetDependencyGraph, AssetEntry, AssetResource, TextureAsset};
use crate::{EngineError, EngineResult};

fn entry(id: &str, dependencies: &[&str]) -> AssetEntry {
    let mut entry = AssetEntry::new(id, pixel(1));
    entry.dependencies = dependencies.iter().map(|s| s.to_string()).collect();
    entry
}

fn pixel(value: u8) -> AssetResource {
    AssetResource::Texture(TextureAsset::from_rgba8([1, 1], vec![value, 0, 0, 255]).unwrap())
}

fn value(asset: &AssetResource) -> u8 {
    let AssetResource::Texture(image) = asset else {
        panic!()
    };
    image.pixels()[0]
}

#[test]
fn rejects_cycles_without_changing_reverse_edges() -> EngineResult<()> {
    let mut graph = AssetDependencyGraph::default();
    graph.insert("image", &[])?;
    graph.insert("material", &["image".into()])?;
    graph.insert("model", &["material".into()])?;
    assert!(graph.set_dependencies("image", &["model".into()]).is_err());
    assert!(graph.set_dependencies("image", &["image".into()]).is_err());
    assert!(
        graph
            .set_dependencies("material", &["missing".into()])
            .is_err()
    );
    assert!(
        graph
            .set_dependencies("material", &["image".into(), "image".into()])
            .is_err()
    );
    assert_eq!(
        graph.transitive_dependencies("model")?,
        ["image", "material"]
    );
    assert_eq!(graph.transitive_dependents("image")?, ["material", "model"]);
    graph.set_dependencies("model", &["image".into()])?;
    assert!(graph.dependents("material")?.is_empty());
    assert_eq!(graph.dependencies("model")?, ["image"]);
    assert_eq!(graph.dependents("image")?, ["material", "model"]);
    Ok(())
}

#[test]
fn shared_dependencies_reload_once_and_commit_together() -> EngineResult<()> {
    let mut source = AssetArchive::default();
    source.insert(entry("base", &[]))?;
    source.insert(entry("independent", &[]))?;
    source.insert(entry("a", &["base"]))?;
    source.insert(entry("b", &["base", "independent"]))?;
    source.insert(entry("combined", &["a", "b"]))?;
    for mut archive in [
        AssetArchive::from_json(&source.to_json()?)?,
        AssetArchive::from_binary(&source.to_binary()?)?,
    ] {
        assert_eq!(
            archive
                .dependency_graph()
                .transitive_dependencies("combined")?,
            ["base", "a", "independent", "b"]
        );
        assert!(archive.invalidate("unknown").is_err());
        archive.invalidate("a")?;
        archive.invalidate("base")?;
        archive.insert(entry("late", &["combined"]))?;
        let expected = ["base", "a", "b", "combined", "late"];
        assert_eq!(archive.invalidated().collect::<Vec<_>>(), expected);
        assert!(
            archive
                .reload_invalidated(|entry, _| {
                    if entry.id == "combined" {
                        return Err(EngineError("Unavailable source".into()));
                    }
                    Ok(pixel(8))
                })
                .is_err()
        );
        assert_eq!(archive.invalidated().collect::<Vec<_>>(), expected);
        assert!(archive.entries().iter().all(|e| value(&e.resource) == 1));
        let mut order = Vec::new();
        let count = archive.reload_invalidated(|entry, deps| {
            order.push(entry.id.clone());
            Ok(pixel(2 + deps.iter().map(|d| value(d)).sum::<u8>()))
        })?;
        assert_eq!(count, 5);
        assert_eq!(order, expected);
        assert_eq!(value(&archive.get("late").unwrap().resource), 13);
        assert_eq!(value(&archive.get("independent").unwrap().resource), 1);
        assert_eq!(archive.invalidated().count(), 0);
    }
    Ok(())
}

#[test]
fn deep_chain_uses_iterative_traversal() -> EngineResult<()> {
    let mut graph = AssetDependencyGraph::default();
    graph.insert("0", &[])?;
    for i in 1..10000 {
        graph.insert(&i.to_string(), &[(i - 1).to_string()])?;
    }
    assert_eq!(graph.transitive_dependents("0")?.len(), 9999);
    assert!(graph.set_dependencies("0", &["9999".into()]).is_err());
    Ok(())
}
