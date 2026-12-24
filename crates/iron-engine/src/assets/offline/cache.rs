use super::error;
use crate::{EngineResult, assets::fingerprint::fingerprint};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
pub(super) struct Metadata {
    version: u32,
    pub source: PathBuf,
    inputs: BTreeMap<PathBuf, u64>,
    details: serde_json::Value,
    pub bytes: u64,
    output_hash: u64,
}

impl Metadata {
    pub fn read(path: &Path) -> EngineResult<Option<Self>> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(error(e)),
        }
    }
    pub fn valid(&self, output: &Path) -> bool {
        self.version == VERSION
            && self.inputs.contains_key(&self.source)
            && fs::metadata(output).is_ok_and(|m| m.is_file() && m.len() == self.bytes)
            && self
                .inputs
                .iter()
                .all(|(path, hash)| fingerprint(path).is_ok_and(|h| h == *hash))
            && fingerprint(output).is_ok_and(|h| h == self.output_hash)
    }
    pub fn new(
        source: PathBuf,
        inputs: BTreeMap<PathBuf, u64>,
        details: serde_json::Value,
        output: &Path,
    ) -> EngineResult<Self> {
        Ok(Self {
            version: VERSION,
            source,
            inputs,
            details,
            bytes: fs::metadata(output).map_err(error)?.len(),
            output_hash: fingerprint(output).map_err(error)?,
        })
    }
}

pub(super) struct Staging {
    pub artifact: PathBuf,
    pub metadata: PathBuf,
    dir: PathBuf,
}

impl Staging {
    pub fn new(dir: PathBuf) -> EngineResult<Self> {
        fs::create_dir(&dir).map_err(|e| error(format!("{}: {e}", dir.display())))?;
        Ok(Self {
            artifact: dir.join("asset"),
            metadata: dir.join("metadata"),
            dir,
        })
    }
    pub fn publish(&self, meta: &Metadata, output: &Path, sidecar: &Path) -> EngineResult<()> {
        fs::write(
            &self.metadata,
            serde_json::to_vec_pretty(meta).map_err(error)?,
        )
        .map_err(error)?;
        fs::rename(&self.artifact, output).map_err(error)?;
        fs::rename(&self.metadata, sidecar).map_err(error)
    }
}
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.artifact);
        let _ = fs::remove_file(&self.metadata);
        let _ = fs::remove_dir(&self.dir);
    }
}
