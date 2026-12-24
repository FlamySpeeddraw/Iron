use super::{EngineResult, data, err};
use crate::{TextureId, backend::GraphicsResourceBackend};
use std::path::Path;

pub struct TextureAsset {
    size: [u32; 2],
    pixels: Vec<u8>,
}
impl TextureAsset {
    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        Self::decode(&std::fs::read(path).map_err(err)?)
    }
    pub fn decode(bytes: &[u8]) -> EngineResult<Self> {
        let format = image::guess_format(bytes).map_err(err)?;
        if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
            return Err(err("Expected PNG or JPEG texture"));
        }
        let rgba = image::load_from_memory_with_format(bytes, format)
            .map_err(err)?
            .into_rgba8();
        Ok(Self {
            size: [rgba.width(), rgba.height()],
            pixels: rgba.into_raw(),
        })
    }
    pub fn from_rgba8(size: [u32; 2], pixels: Vec<u8>) -> EngineResult<Self> {
        let length = (size[0] as usize)
            .checked_mul(size[1] as usize)
            .and_then(|n| n.checked_mul(4));
        if size.contains(&0) || length != Some(pixels.len()) {
            return Err(err("Invalid RGBA8 dimensions or pixel count"));
        }
        Ok(Self { size, pixels })
    }
    pub fn size(&self) -> [u32; 2] {
        self.size
    }
    pub(crate) fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
    pub fn upload(&self, backend: &mut dyn GraphicsResourceBackend) -> EngineResult<TextureId> {
        let id = backend.create_texture_rgba8(self.size)?;
        if let Err(error) = backend.write_texture_rgba8(id, &self.pixels) {
            backend.destroy_texture(id)?;
            return Err(error);
        }
        Ok(id)
    }
}

#[derive(Debug)]
pub struct ImportedTexture {
    pub name: Option<String>,
    pub image: usize,
    pub wrap: [gltf::texture::WrappingMode; 2],
    pub min_filter: Option<gltf::texture::MinFilter>,
    pub mag_filter: Option<gltf::texture::MagFilter>,
}
pub(super) fn images(
    doc: &gltf::Document,
    buffers: &[Vec<u8>],
    root: Option<&Path>,
    files: &mut std::collections::BTreeSet<std::path::PathBuf>,
) -> EngineResult<Vec<TextureAsset>> {
    doc.images()
        .map(|image| match image.source() {
            gltf::image::Source::Uri { uri, .. } => {
                TextureAsset::decode(&data::read_uri(root, uri, |path, _| {
                    files.insert(path);
                })?)
            }
            gltf::image::Source::View { view, .. } => TextureAsset::decode(
                &buffers[view.buffer().index()][view.offset()..view.offset() + view.length()],
            ),
        })
        .collect()
}
pub(super) fn textures(doc: &gltf::Document) -> Vec<ImportedTexture> {
    doc.textures()
        .map(|texture| {
            let s = texture.sampler();
            ImportedTexture {
                name: texture.name().map(str::to_owned),
                image: texture.source().index(),
                wrap: [s.wrap_s(), s.wrap_t()],
                min_filter: s.min_filter(),
                mag_filter: s.mag_filter(),
            }
        })
        .collect()
}
