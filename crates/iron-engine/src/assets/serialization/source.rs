use super::error;
use crate::{EngineResult, ImportedModel, assets::import::data};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::path::Path;

pub struct ModelSource {
    bytes: Vec<u8>,
    model: ImportedModel,
}

impl ModelSource {
    pub fn new(bytes: Vec<u8>) -> EngineResult<Self> {
        let model = ImportedModel::from_slice(&bytes)?;
        Ok(Self { bytes, model })
    }

    pub fn model(&self) -> &ImportedModel {
        &self.model
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        Self::load_tracked(path.as_ref(), |_, _| {})
    }
    pub(in crate::assets) fn load_tracked(
        path: &Path,
        mut track: impl FnMut(std::path::PathBuf, &[u8]),
    ) -> EngineResult<Self> {
        let path = path.canonicalize().map_err(error)?;
        let bytes = std::fs::read(&path).map_err(error)?;
        let mut glb = bytes
            .starts_with(b"glTF")
            .then(|| gltf::binary::Glb::from_slice(&bytes))
            .transpose()
            .map_err(error)?;
        let json = glb.as_ref().map_or(bytes.as_slice(), |g| g.json.as_ref());
        let mut doc: serde_json::Value = serde_json::from_slice(json).map_err(error)?;
        let mut changed = false;
        for key in ["buffers", "images"] {
            let Some(items) = doc.get_mut(key).and_then(|v| v.as_array_mut()) else {
                continue;
            };
            for item in items {
                let Some(uri) = item.get("uri").and_then(|v| v.as_str()) else {
                    continue;
                };
                if uri.starts_with("data:") {
                    continue;
                }
                let content = data::read_uri(path.parent(), uri, &mut track)?;
                let mime = if key == "buffers" {
                    "application/octet-stream"
                } else {
                    match image::guess_format(&content).map_err(error)? {
                        image::ImageFormat::Png => "image/png",
                        image::ImageFormat::Jpeg => "image/jpeg",
                        _ => return Err(error("Unsupported model image")),
                    }
                };
                item["uri"] = format!("data:{mime};base64,{}", STANDARD.encode(content)).into();
                changed = true;
            }
        }
        if !changed {
            return Self::new(bytes);
        }
        let json = serde_json::to_vec(&doc).map_err(error)?;
        if let Some(g) = &mut glb {
            g.json = json.into();
            Self::new(g.to_vec().map_err(error)?)
        } else {
            Self::new(json)
        }
    }
}
