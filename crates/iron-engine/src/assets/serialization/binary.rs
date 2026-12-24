use super::{AssetArchive, AssetEntry, AssetResource, error};
use crate::{EngineResult, Material, Mesh, TextureAsset, Vertex};
use std::path::Path;

const MAGIC: &[u8; 8] = b"IRONASST";
const HEADER: usize = 20;
const MESH: u8 = 1;
const MATERIAL: u8 = 2;
const TEXTURE: u8 = 3;
const MODEL: u8 = 4;

fn count(out: &mut Vec<u8>, n: usize) -> EngineResult<()> {
    out.extend(u32::try_from(n).map_err(error)?.to_le_bytes());
    Ok(())
}

fn block(out: &mut Vec<u8>, bytes: &[u8]) -> EngineResult<()> {
    count(out, bytes.len())?;
    out.extend_from_slice(bytes);
    Ok(())
}

impl AssetArchive {
    pub const BINARY_VERSION: [u32; 2] = [1, 0];

    pub fn to_binary(&self) -> EngineResult<Vec<u8>> {
        let mut out = MAGIC.to_vec();
        for n in Self::BINARY_VERSION {
            out.extend(n.to_le_bytes());
        }
        out.extend([0; 4]);
        count(&mut out, self.entries.len())?;
        for entry in &self.entries {
            block(&mut out, entry.id.as_bytes())?;
            count(&mut out, entry.metadata.len())?;
            for (key, value) in &entry.metadata {
                block(&mut out, key.as_bytes())?;
                block(&mut out, value.as_bytes())?;
            }
            count(&mut out, entry.dependencies.len())?;
            for id in &entry.dependencies {
                block(&mut out, id.as_bytes())?;
            }
            match &entry.resource {
                AssetResource::Mesh(mesh) => {
                    out.extend([MESH, u8::from(mesh.static_occluder()?)]);
                    count(&mut out, mesh.vertices().len())?;
                    count(&mut out, mesh.indices().len())?;
                    for v in mesh.vertices() {
                        for f in v.position.into_iter().chain(v.normal) {
                            out.extend(f.to_le_bytes());
                        }
                    }
                    for i in mesh.indices() {
                        out.extend(i.to_le_bytes());
                    }
                }
                AssetResource::Material(m) => {
                    out.push(MATERIAL);
                    for f in m
                        .albedo
                        .into_iter()
                        .chain([m.metallic, m.roughness, m.emission])
                    {
                        out.extend(f.to_le_bytes());
                    }
                }
                AssetResource::Texture(t) => {
                    out.push(TEXTURE);
                    for n in t.size() {
                        out.extend(n.to_le_bytes());
                    }
                    block(&mut out, t.pixels())?;
                }
                AssetResource::Model(source) => {
                    out.push(MODEL);
                    block(&mut out, source.bytes())?;
                }
            }
        }
        let crc = crc32fast::hash(&out[HEADER..]);
        out[16..HEADER].copy_from_slice(&crc.to_le_bytes());
        Ok(out)
    }

    pub fn from_binary(bytes: &[u8]) -> EngineResult<Self> {
        let mut reader = Reader(bytes);
        if reader.take(8)? != MAGIC
            || reader.word()? != Self::BINARY_VERSION[0]
            || reader.word()? > Self::BINARY_VERSION[1]
        {
            return Err(error("Unsupported binary archive"));
        }
        if reader.word()? != crc32fast::hash(reader.0) {
            return Err(error("Binary archive checksum mismatch"));
        }
        let mut archive = Self::default();
        for _ in 0..reader.word()? {
            let id = reader.string()?;
            let mut metadata = std::collections::BTreeMap::new();
            for _ in 0..reader.word()? {
                if metadata
                    .insert(reader.string()?, reader.string()?)
                    .is_some()
                {
                    return Err(error("Duplicate metadata key"));
                }
            }
            let mut dependencies = Vec::new();
            for _ in 0..reader.word()? {
                dependencies.push(reader.string()?);
            }
            archive.insert(AssetEntry {
                id,
                metadata,
                dependencies,
                resource: reader.resource()?,
            })?;
        }
        if !reader.0.is_empty() {
            return Err(error("Trailing binary data"));
        }
        Ok(archive)
    }

    pub fn save_binary(&self, path: impl AsRef<Path>) -> EngineResult<()> {
        std::fs::write(path, self.to_binary()?).map_err(error)
    }

    pub fn load_binary(path: impl AsRef<Path>) -> EngineResult<Self> {
        Self::from_binary(&std::fs::read(path).map_err(error)?)
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> EngineResult<&'a [u8]> {
        let (data, rest) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| error("Truncated binary archive"))?;
        self.0 = rest;
        Ok(data)
    }

    fn word(&mut self) -> EngineResult<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().map_err(error)?))
    }

    fn block(&mut self) -> EngineResult<&'a [u8]> {
        let n = self.word()?;
        self.take(n as usize)
    }

    fn string(&mut self) -> EngineResult<String> {
        Ok(std::str::from_utf8(self.block()?)
            .map_err(error)?
            .to_owned())
    }

    fn triple(&mut self) -> EngineResult<[f32; 3]> {
        Ok([self.word()?, self.word()?, self.word()?].map(f32::from_bits))
    }

    fn resource(&mut self) -> EngineResult<AssetResource> {
        match self.take(1)?[0] {
            MESH => {
                let occluder = match self.take(1)?[0] {
                    0 => false,
                    1 => true,
                    _ => return Err(error("Invalid occluder flag")),
                };
                let nv = self.word()? as usize;
                let ni = self.word()? as usize;
                if nv > self.0.len() / 24 || ni > (self.0.len() - nv * 24) / 4 {
                    return Err(error("Invalid mesh lengths"));
                }
                let mut vertices = Vec::with_capacity(nv);
                for _ in 0..nv {
                    vertices.push(Vertex {
                        position: self.triple()?,
                        normal: self.triple()?,
                    });
                }
                let mesh = if ni == 0 {
                    Mesh::new(vertices)
                } else {
                    let mut indices = Vec::with_capacity(ni);
                    for _ in 0..ni {
                        indices.push(self.word()?);
                    }
                    Mesh::from_indexed_vertices(vertices, indices)
                }?;
                Ok(AssetResource::Mesh(mesh.with_occluder(occluder)))
            }
            MATERIAL => {
                let albedo = self.triple()?;
                let [metallic, roughness, emission] = self.triple()?;
                Ok(AssetResource::Material(Material {
                    albedo,
                    metallic,
                    roughness,
                    emission,
                }))
            }
            TEXTURE => Ok(AssetResource::Texture(TextureAsset::from_rgba8(
                [self.word()?, self.word()?],
                self.block()?.to_vec(),
            )?)),
            MODEL => AssetResource::model(self.block()?.to_vec()),
            _ => Err(error("Unknown binary resource type")),
        }
    }
}
