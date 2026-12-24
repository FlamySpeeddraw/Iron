use super::{EngineError, EngineResult, err};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::path::{Component, Path};

#[cfg(test)]
pub(in crate::assets) fn uri(root: Option<&Path>, uri: &str) -> EngineResult<Vec<u8>> {
    read_uri(root, uri, |_, _| {})
}
pub(in crate::assets) fn read_uri(
    root: Option<&Path>,
    uri: &str,
    track: impl FnOnce(std::path::PathBuf, &[u8]),
) -> EngineResult<Vec<u8>> {
    if let Some(data) = uri.strip_prefix("data:") {
        let (kind, payload) = data
            .split_once(',')
            .ok_or_else(|| err("Malformed data URI"))?;
        if !kind.ends_with(";base64") {
            return Err(err("Only base64 data URIs are supported"));
        }
        return STANDARD.decode(payload).map_err(err);
    }
    let root = root.ok_or_else(|| err("External resource requires a model directory"))?;
    let mut bytes = uri.bytes();
    let mut path = Vec::new();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let mut digit = || {
                bytes
                    .next()
                    .and_then(|v| (v as char).to_digit(16))
                    .ok_or_else(|| err("Invalid URI escape"))
            };
            path.push((digit()? * 16 + digit()?) as u8);
        } else {
            path.push(b);
        }
    }
    let name = String::from_utf8(path).map_err(err)?;
    if name.contains([':', char::from(92), '?', '#'])
        || Path::new(&name)
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(err("Expected a relative model resource path"));
    }
    let file = root.join(name).canonicalize().map_err(err)?;
    if !file.starts_with(root) {
        return Err(err("Resource outside model directory"));
    }
    let bytes = std::fs::read(&file).map_err(err)?;
    track(file, &bytes);
    Ok(bytes)
}

pub(super) fn read(
    bytes: &[u8],
    root: Option<&Path>,
    files: &mut std::collections::BTreeSet<std::path::PathBuf>,
) -> EngineResult<(gltf::Document, Vec<Vec<u8>>)> {
    let parsed = gltf::Gltf::from_slice_without_validation(bytes).map_err(err)?;
    let json = parsed.document.into_json();
    if json.asset.version != "2.0" || !json.extensions_required.is_empty() {
        return Err(err("Expected core glTF 2.0 without required extensions"));
    }
    for mesh in &json.meshes {
        for p in &mesh.primitives {
            if p.attributes
                .values()
                .any(|a| a.value() >= json.accessors.len())
            {
                return Err(err("Attribute accessor out of range"));
            }
        }
    }
    for a in &json.animations {
        if a.channels.iter().any(|c| {
            c.sampler.value() >= a.samplers.len() || c.target.node.value() >= json.nodes.len()
        }) || a.samplers.iter().any(|s| {
            s.input.value() >= json.accessors.len() || s.output.value() >= json.accessors.len()
        }) {
            return Err(err("Animation reference out of range"));
        }
    }
    for image in &json.images {
        if image.uri.is_some() == image.buffer_view.is_some()
            || image.buffer_view.is_some() && image.mime_type.is_none()
        {
            return Err(err("Invalid image source"));
        }
    }
    let doc = gltf::Document::from_json(json).map_err(err)?;
    let mut blob = parsed.blob;
    let mut buffers = Vec::new();
    for b in doc.buffers() {
        let data = match b.source() {
            gltf::buffer::Source::Bin => {
                blob.take().ok_or_else(|| err("Missing GLB binary chunk"))?
            }
            gltf::buffer::Source::Uri(s) => read_uri(root, s, |path, _| {
                files.insert(path);
            })?,
        };
        if b.length() == 0 || data.len() < b.length() {
            return Err(EngineError(format!("Truncated glTF buffer {}", b.index())));
        }
        buffers.push(data);
    }
    for v in doc.views() {
        if v.length() == 0
            || v.offset()
                .checked_add(v.length())
                .is_none_or(|end| end > v.buffer().length())
        {
            return Err(err("Buffer view out of bounds"));
        }
    }
    for a in doc.accessors() {
        if a.sparse().is_some() {
            return Err(err("Sparse glTF accessors are unsupported"));
        }
        let v = a.view().ok_or_else(|| err("Missing accessor view"))?;
        let stride = v.stride().unwrap_or(a.size());
        let size = a
            .count()
            .checked_sub(1)
            .and_then(|n| n.checked_mul(stride))
            .and_then(|n| n.checked_add(a.size()))
            .and_then(|n| n.checked_add(a.offset()));
        if stride < a.size()
            || stride > 252
            || !stride.is_multiple_of(a.data_type().size())
            || size.is_none_or(|n| n > v.length())
            || !(v.offset() + a.offset()).is_multiple_of(a.data_type().size())
        {
            return Err(err("Invalid accessor size, alignment or stride"));
        }
    }
    Ok((doc, buffers))
}
pub(super) fn check(
    a: &gltf::Accessor<'_>,
    dims: gltf::accessor::Dimensions,
    types: &[gltf::accessor::DataType],
) -> EngineResult<()> {
    if a.dimensions() != dims
        || !types.contains(&a.data_type())
        || a.data_type() == gltf::accessor::DataType::F32 && a.normalized()
    {
        return Err(err("Invalid accessor component type or dimensions"));
    }
    Ok(())
}
