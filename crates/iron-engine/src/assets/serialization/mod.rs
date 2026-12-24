mod binary;
mod reload;
mod resource;
mod source;
#[cfg(test)]
mod tests;

use crate::{EngineError, EngineResult};
pub use resource::{AssetResource, ModelSource};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const FORMAT: &str = "iron.assets";
const VERSION: [u32; 2] = [1, 0];

fn error(message: impl std::fmt::Display) -> EngineError {
    EngineError(format!("Asset archive: {message}"))
}

#[derive(Serialize, Deserialize)]
pub struct AssetEntry {
    pub id: String,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    pub resource: AssetResource,
}

impl AssetEntry {
    pub fn new(id: impl Into<String>, resource: AssetResource) -> Self {
        Self {
            id: id.into(),
            metadata: BTreeMap::new(),
            dependencies: Vec::new(),
            resource,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Document<T> {
    format: String,
    version: [u32; 2],
    assets: T,
}

#[derive(Default)]
pub struct AssetArchive {
    entries: Vec<AssetEntry>,
    graph: super::AssetDependencyGraph,
    invalid: BTreeSet<usize>,
}

impl AssetArchive {
    pub const VERSION: [u32; 2] = VERSION;

    pub fn insert(&mut self, entry: AssetEntry) -> EngineResult<()> {
        if entry.metadata.keys().any(|k| k.trim().is_empty()) {
            return Err(error("Empty metadata key"));
        }
        entry.resource.validate()?;
        self.graph.insert(&entry.id, &entry.dependencies)?;
        if !self.invalid.is_empty()
            && self
                .graph
                .dependency_indices(self.entries.len())
                .iter()
                .any(|i| self.invalid.contains(i))
        {
            self.invalid.insert(self.entries.len());
        }
        self.entries.push(entry);
        Ok(())
    }

    pub fn entries(&self) -> &[AssetEntry] {
        &self.entries
    }

    pub fn get(&self, id: &str) -> Option<&AssetEntry> {
        self.graph.index(id).map(|i| &self.entries[i])
    }

    pub fn to_json(&self) -> EngineResult<Vec<u8>> {
        serde_json::to_vec(&Document {
            format: FORMAT.into(),
            version: VERSION,
            assets: &self.entries,
        })
        .map_err(error)
    }

    pub fn from_json(bytes: &[u8]) -> EngineResult<Self> {
        let doc: Document<&serde_json::value::RawValue> =
            serde_json::from_slice(bytes).map_err(error)?;
        if doc.format != FORMAT || doc.version[0] != VERSION[0] || doc.version[1] > VERSION[1] {
            return Err(error(format!(
                "Unsupported format {} {:?}",
                doc.format, doc.version
            )));
        }
        let mut archive = Self::default();
        for entry in serde_json::from_str::<Vec<AssetEntry>>(doc.assets.get()).map_err(error)? {
            archive.insert(entry)?;
        }
        Ok(archive)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> EngineResult<()> {
        std::fs::write(path, self.to_json()?).map_err(error)
    }

    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        Self::from_json(&std::fs::read(path).map_err(error)?)
    }
}
