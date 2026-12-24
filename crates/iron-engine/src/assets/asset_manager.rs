use super::{AssetStatistics, EnvironmentMap, ImportedModel, TextureAsset};
use crate::{EngineError, EngineResult, Mesh};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Weak},
};

#[derive(Default)]
pub struct AssetManager {
    models: HashMap<PathBuf, Weak<Mesh>>,
    imported: HashMap<PathBuf, Weak<ImportedModel>>,
    textures: HashMap<PathBuf, Weak<TextureAsset>>,
    maps: HashMap<PathBuf, Weak<EnvironmentMap>>,
}

fn load<T>(
    cache: &mut HashMap<PathBuf, Weak<T>>,
    path: &Path,
    read: impl FnOnce(&Path) -> EngineResult<T>,
) -> EngineResult<Arc<T>> {
    let path = path
        .canonicalize()
        .map_err(|e| EngineError(format!("{}: {e}", path.display())))?;
    if let Some(asset) = cache.get(&path).and_then(Weak::upgrade) {
        return Ok(asset);
    }
    let asset = Arc::new(read(&path)?);
    cache.insert(path, Arc::downgrade(&asset));
    Ok(asset)
}

impl AssetManager {
    pub fn load_model(&mut self, path: impl AsRef<Path>) -> EngineResult<Arc<ImportedModel>> {
        load(&mut self.imported, path.as_ref(), |p| {
            ImportedModel::load(p)
        })
    }
    pub fn load_texture(&mut self, path: impl AsRef<Path>) -> EngineResult<Arc<TextureAsset>> {
        load(&mut self.textures, path.as_ref(), |p| TextureAsset::load(p))
    }
    pub fn load_obj(&mut self, path: impl AsRef<Path>) -> EngineResult<Arc<Mesh>> {
        load(&mut self.models, path.as_ref(), |p| Mesh::load_obj(p))
    }
    pub fn load_environment(
        &mut self,
        path: impl AsRef<Path>,
    ) -> EngineResult<Arc<EnvironmentMap>> {
        load(&mut self.maps, path.as_ref(), |p| EnvironmentMap::load(p))
    }
    pub fn invalidate_file(&mut self, path: impl AsRef<Path>) -> EngineResult<Vec<PathBuf>> {
        let path = path.as_ref();
        let path = match path.canonicalize() {
            Ok(path) => path,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let name = path.file_name().ok_or_else(|| EngineError(e.to_string()))?;
                let parent = path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                parent
                    .canonicalize()
                    .map_err(|e| EngineError(e.to_string()))?
                    .join(name)
            }
            Err(e) => return Err(EngineError(e.to_string())),
        };
        let mut affected = Vec::new();
        self.imported.retain(|key, weak| {
            if key != &path
                && weak
                    .upgrade()
                    .is_some_and(|model| model.external_files().contains(&path))
            {
                affected.push(key.clone());
                return false;
            }
            true
        });
        affected.sort_unstable();
        let removed = self.imported.remove(&path).is_some()
            | self.models.remove(&path).is_some()
            | self.textures.remove(&path).is_some()
            | self.maps.remove(&path).is_some();
        if removed || !affected.is_empty() {
            affected.insert(0, path)
        }
        Ok(affected)
    }
    pub fn prune(&mut self) {
        self.models.retain(|_, a| a.strong_count() > 0);
        self.imported.retain(|_, a| a.strong_count() > 0);
        self.textures.retain(|_, a| a.strong_count() > 0);
        self.maps.retain(|_, a| a.strong_count() > 0);
    }
    pub fn statistics(&self) -> AssetStatistics {
        AssetStatistics {
            models: self
                .imported
                .values()
                .filter(|v| v.strong_count() > 0)
                .count()
                + self
                    .models
                    .values()
                    .filter(|v| v.strong_count() > 0)
                    .count(),
            model_references: self
                .imported
                .values()
                .map(Weak::strong_count)
                .sum::<usize>()
                + self.models.values().map(Weak::strong_count).sum::<usize>(),
            textures: self
                .textures
                .values()
                .filter(|v| v.strong_count() > 0)
                .count()
                + self.maps.values().filter(|v| v.strong_count() > 0).count(),
            texture_references: self
                .textures
                .values()
                .map(Weak::strong_count)
                .sum::<usize>()
                + self.maps.values().map(Weak::strong_count).sum::<usize>(),
            ..Default::default()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_are_shared_and_released() {
        let path = std::env::temp_dir().join(format!("iron-model-{}.obj", std::process::id()));
        std::fs::write(&path, "v 0 0 0\nv 0 1 0\nv 1 0 0\nf 1 2 3\n").unwrap();
        let mut manager = AssetManager::default();
        let first = manager.load_obj(&path).unwrap();
        let second = manager.load_obj(&path).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(manager.statistics().model_references, 2);
        drop((first, second));
        manager.prune();
        assert!(manager.statistics().is_empty());
        std::fs::remove_file(path).unwrap();
    }
}
