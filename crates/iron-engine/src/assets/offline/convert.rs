use super::error;
use crate::assets::fingerprint::fingerprint_bytes;
use crate::{
    AssetArchive, AssetEntry, AssetResource, EngineResult, Material, Mesh, ModelSource,
    ReloadSource, ShaderVariant, TextureAsset, Vertex, graphics::geometry::optimize_packed,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub(super) enum Kind {
    Texture,
    Mesh,
    Model,
    Material,
    Shader,
}

impl Kind {
    pub fn from_path(path: &Path) -> EngineResult<Self> {
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match extension.as_str() {
            "png" | "jpeg" | "jpg" => Ok(Self::Texture),
            "obj" => Ok(Self::Mesh),
            "gltf" | "glb" => Ok(Self::Model),
            "json"
                if path
                    .file_stem()
                    .and_then(|s| Path::new(s).extension())
                    .is_some_and(|s| s.eq_ignore_ascii_case("material")) =>
            {
                Ok(Self::Material)
            }
            "wgsl" => Ok(Self::Shader),
            _ => Err(error(format!("Unsupported source {}", path.display()))),
        }
    }

    pub fn suffix(&self) -> &'static str {
        match self {
            Self::Texture => "irtx",
            Self::Shader => "prepared.wgsl",
            _ => "iron",
        }
    }

    pub fn convert(
        &self,
        source: &Path,
        output: &Path,
        files: &mut BTreeMap<PathBuf, u64>,
    ) -> EngineResult<Value> {
        let (resource, mut details) = match self {
            Self::Texture => {
                let texture = TextureAsset::load(source)?.compress(true)?;
                texture.save(output)?;
                return Ok(json!({
                    "kind":"texture",
                    "size":texture.size(),
                    "levels":texture.levels(),
                    "format":format!("{:?}",texture.format()),
                    "payload_bytes":texture.data().len()
                }));
            }
            Self::Shader => return shader(source, output, files),
            Self::Mesh => mesh(source)?,
            Self::Material => (
                AssetResource::Material(Material::read_source(source)?),
                json!({"kind":"material"}),
            ),
            Self::Model => {
                let source = ModelSource::load_tracked(source, |path, data| {
                    files.entry(path).or_insert_with(|| fingerprint_bytes(data));
                })?;
                let model = source.model();
                let info = json!({
                    "kind":"model",
                    "meshes":model.meshes().len(),
                    "images":model.images().len(),
                    "animations":model.animations().len(),
                    "materials":model.materials().len()
                });
                (AssetResource::Model(Box::new(source)), info)
            }
        };
        let id = source
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| error("Expected UTF-8 asset name"))?;
        let mut archive = AssetArchive::default();
        archive.insert(AssetEntry::new(id, resource))?;
        archive.save_binary(output)?;
        details["id"] = json!(id);
        Ok(details)
    }
}

fn mesh(source: &Path) -> EngineResult<(AssetResource, Value)> {
    let input = Mesh::load_obj(source)?;
    let packed = input
        .vertices()
        .iter()
        .map(|v| {
            let [x, y, z] = v.position;
            let [nx, ny, nz] = v.normal;
            [x, y, z, nx, ny, nz]
        })
        .collect::<Vec<_>>();
    drop(input);
    let count = packed.len();
    let (vertices, indices) = optimize_packed(&packed, None);
    drop(packed);
    let vertices = vertices
        .into_iter()
        .map(|[x, y, z, nx, ny, nz]| Vertex {
            position: [x, y, z],
            normal: [nx, ny, nz],
        })
        .collect();
    let mesh = Mesh::from_indexed_vertices(vertices, indices)?;
    let info = json!({
        "kind":"mesh",
        "source_vertices":count,
        "vertices":mesh.vertices().len(),
        "triangles":mesh.indices().len()/3
    });
    Ok((AssetResource::Mesh(mesh), info))
}

fn shader(source: &Path, output: &Path, files: &mut BTreeMap<PathBuf, u64>) -> EngineResult<Value> {
    let text = ShaderVariant::default().preprocess_tracked(source, &mut |path, text| {
        files
            .entry(path.to_owned())
            .or_insert_with(|| fingerprint_bytes(text.as_bytes()));
    })?;
    let module = naga::front::wgsl::parse_str(&text).map_err(|e| error(e.emit_to_string(&text)))?;
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .map_err(|e| error(e.emit_to_string(&text)))?;
    let stages = module
        .entry_points
        .iter()
        .filter(|e| e.name == "main")
        .map(|e| format!("{:?}", e.stage))
        .collect::<Vec<_>>();
    if stages.is_empty() {
        return Err(error("Expected a WGSL main entry point"));
    }
    fs::write(output, text).map_err(error)?;
    Ok(json!({"kind":"shader","language":"wgsl","stages":stages}))
}
