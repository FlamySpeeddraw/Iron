use super::error;
use crate::{
    AssetResource, EngineResult, ImportedModel, Material, Mesh, SampledFormat, SampledTexture,
    TextureAsset,
};
use std::path::Path;

pub trait ReloadSource: Sized + Send + 'static {
    fn read_source(path: &Path) -> EngineResult<Self>;
    fn dependencies(&self) -> impl Iterator<Item = &Path> {
        std::iter::empty()
    }
}
impl ReloadSource for ImportedModel {
    fn read_source(path: &Path) -> EngineResult<Self> {
        Self::load(path)
    }
    fn dependencies(&self) -> impl Iterator<Item = &Path> {
        self.external_files().iter().map(|p| p.as_path())
    }
}
impl ReloadSource for Mesh {
    fn read_source(path: &Path) -> EngineResult<Self> {
        Self::load_obj(path)
    }
}
impl ReloadSource for Material {
    fn read_source(path: &Path) -> EngineResult<Self> {
        let value = serde_json::from_slice(&std::fs::read(path).map_err(error)?).map_err(error)?;
        AssetResource::Material(value).validate()?;
        Ok(value)
    }
}
impl ReloadSource for SampledTexture {
    fn read_source(path: &Path) -> EngineResult<Self> {
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("irtx"))
        {
            return Self::load(path);
        }
        let image = TextureAsset::load(path)?;
        Self::new(image.size(), SampledFormat::Rgba8, 1, image.into_pixels())
    }
}
impl ReloadSource for String {
    fn read_source(path: &Path) -> EngineResult<Self> {
        std::fs::read_to_string(path).map_err(error)
    }
}
