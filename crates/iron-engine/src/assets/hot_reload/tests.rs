use super::*;
use crate::Material;
use std::fs;

fn check<T: ReloadSource>(asset: &mut HotAsset<T>, jobs: &JobSystem) -> EngineResult<bool> {
    assert!(!asset.poll(jobs, |_| panic!())?);
    assert!(asset.is_checking());
    jobs.wait_idle();
    asset.poll(jobs, |_| Ok(()))
}

#[test]
fn same_length_edits_deletion_and_recovery() -> EngineResult<()> {
    let jobs = JobSystem::new(1).map_err(error)?;
    let path = std::env::temp_dir().join(format!("iron-watch-{}.json", std::process::id()));
    let mut material = Material {
        albedo: [1.; 3],
        metallic: 0.1,
        roughness: 0.4,
        emission: 0.,
    };
    let write = |m: &Material| fs::write(&path, serde_json::to_vec(m).unwrap()).unwrap();
    write(&material);
    let mut asset = HotAsset::<Material>::load(&path)?;
    asset.set_interval(Duration::ZERO);
    assert!(!check(&mut asset, &jobs)?);
    material.roughness = 0.8;
    write(&material);
    assert!(check(&mut asset, &jobs)?);
    assert_eq!(asset.value().roughness, 0.8);
    material.roughness = 1.5;
    write(&material);
    assert!(check(&mut asset, &jobs).is_err());
    assert_eq!(asset.value().roughness, 0.8);
    fs::remove_file(&path).unwrap();
    assert!(check(&mut asset, &jobs).is_err());
    material.roughness = 0.7;
    write(&material);
    assert!(check(&mut asset, &jobs)?);
    assert_eq!(asset.value().roughness, 0.7);
    fs::remove_file(path).unwrap();
    Ok(())
}

#[test]
fn unchanged_texture_does_not_repeat_application() -> EngineResult<()> {
    let jobs = JobSystem::new(1).map_err(error)?;
    let path = std::env::temp_dir().join(format!("iron-watch-{}.png", std::process::id()));
    let write =
        |red| image::save_buffer(&path, &[red, 0, 0, 255], 1, 1, image::ColorType::Rgba8).unwrap();
    write(42);
    let mut texture = HotAsset::<SampledTexture>::load(&path)?;
    texture.set_interval(Duration::ZERO);
    write(80);
    assert!(check(&mut texture, &jobs)?);
    assert_eq!(texture.value().data(), [80, 0, 0, 255]);
    write(80);
    assert!(!check(&mut texture, &jobs)?);
    fs::remove_file(path).unwrap();
    Ok(())
}
