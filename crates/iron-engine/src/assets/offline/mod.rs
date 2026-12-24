mod cache;
mod convert;

use crate::{EngineError, EngineResult, assets::fingerprint::fingerprint};
use cache::{Metadata, Staging};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn error(e: impl std::fmt::Display) -> EngineError {
    EngineError(format!("Offline processing: {e}"))
}

pub struct OfflineProcessor {
    directory: PathBuf,
}

#[derive(Debug)]
pub struct ProcessedAsset {
    pub output: PathBuf,
    pub metadata: PathBuf,
    pub cached: bool,
    pub bytes: u64,
}

impl OfflineProcessor {
    pub fn new(directory: impl AsRef<Path>) -> EngineResult<Self> {
        fs::create_dir_all(&directory).map_err(error)?;
        Ok(Self {
            directory: directory.as_ref().canonicalize().map_err(error)?,
        })
    }

    pub fn process(&self, source: impl AsRef<Path>) -> EngineResult<ProcessedAsset> {
        let source = source.as_ref().canonicalize().map_err(error)?;
        let kind = convert::Kind::from_path(&source)?;
        let name = source
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| error("Expected UTF-8 asset name"))?;
        let target = format!("{name}.{}", kind.suffix());
        let output = self.directory.join(&target);
        let metadata = self.directory.join(format!("{target}.meta.json"));
        let previous = Metadata::read(&metadata)?;
        if let Some(record) = previous {
            if record.source != source {
                return Err(error(format!(
                    "Output reserved by {}",
                    record.source.display()
                )));
            }
            if record.valid(&output) {
                return Ok(ProcessedAsset {
                    output,
                    metadata,
                    cached: true,
                    bytes: record.bytes,
                });
            }
        } else if output.try_exists().map_err(error)? || metadata.try_exists().map_err(error)? {
            return Err(error(format!("Unrecognized existing output for {name}")));
        }
        let staging = Staging::new(self.directory.join(format!(".{target}.building")))?;
        let initial = fingerprint(&source).map_err(error)?;
        let mut inputs = BTreeMap::new();
        inputs.insert(source.clone(), initial);
        let details = kind.convert(&source, &staging.artifact, &mut inputs)?;
        for (path, hash) in &inputs {
            if fingerprint(path).map_err(error)? != *hash {
                return Err(error(format!(
                    "Input changed during processing: {}",
                    path.display()
                )));
            }
        }
        let record = Metadata::new(source, inputs, details, &staging.artifact)?;
        staging.publish(&record, &output, &metadata)?;
        Ok(ProcessedAsset {
            output,
            metadata,
            cached: false,
            bytes: record.bytes,
        })
    }
}
