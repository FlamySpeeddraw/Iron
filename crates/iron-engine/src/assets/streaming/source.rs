use crate::{EngineResult, Mesh, SampledFormat, SampledTexture, TextureAsset};
use std::path::PathBuf;

pub enum StreamSource {
    Texture(PathBuf),
    Image(PathBuf),
    Obj(PathBuf),
}
pub(super) enum Payload {
    Texture(SampledTexture),
    Mesh(Vec<u8>),
}
impl StreamSource {
    pub(super) fn read(self) -> EngineResult<Payload> {
        match self {
            Self::Texture(path) => Ok(Payload::Texture(SampledTexture::load(path)?)),
            Self::Image(path) => {
                let image = TextureAsset::load(path)?;
                Ok(Payload::Texture(SampledTexture::new(
                    image.size(),
                    SampledFormat::Rgba8,
                    1,
                    image.into_pixels(),
                )?))
            }
            Self::Obj(path) => {
                let mesh = Mesh::load_obj(path)?;
                let mut bytes = Vec::with_capacity(mesh.vertices().len() * 24);
                for vertex in mesh.vertices() {
                    for component in vertex.position.into_iter().chain(vertex.normal) {
                        bytes.extend(component.to_ne_bytes());
                    }
                }
                Ok(Payload::Mesh(bytes))
            }
        }
    }
}
