use std::path::{Path, PathBuf};

use crate::{EngineError, EngineResult, ShaderId, TextureConfig, TextureFormat};

fn canonical_path(path: &Path) -> EngineResult<PathBuf> {
    path.canonicalize()
        .map_err(|source| EngineError::AssetPath {
            path: path.to_path_buf(),
            source,
        })
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ShaderAssetKey {
    pub variant: crate::ShaderVariant,
    pub vertex: PathBuf,
    pub fragment: PathBuf,
}

impl ShaderAssetKey {
    pub(crate) fn new(
        vertex: &Path,
        fragment: &Path,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<Self> {
        Ok(Self {
            variant: variant.clone(),
            vertex: canonical_path(vertex)?,
            fragment: canonical_path(fragment)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TextureAssetKey {
    pub path: PathBuf,
    pub format: TextureFormat,
    pub config: TextureConfig,
}

impl TextureAssetKey {
    pub(crate) fn new(
        path: &Path,
        format: TextureFormat,
        config: TextureConfig,
    ) -> EngineResult<Self> {
        Ok(Self {
            path: canonical_path(path)?,
            format,
            config,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ModelAssetKey {
    pub path: PathBuf,
    pub shader: ShaderId,
}

impl ModelAssetKey {
    pub(crate) fn new(path: &Path, shader: ShaderId) -> EngineResult<Self> {
        Ok(Self {
            path: canonical_path(path)?,
            shader,
        })
    }
}
