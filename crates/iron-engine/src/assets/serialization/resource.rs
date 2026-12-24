use super::error;
use crate::{EngineResult, Material, Mesh, TextureAsset, Vertex};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use super::source::ModelSource;

pub enum AssetResource {
    Mesh(Mesh),
    Material(Material),
    Texture(TextureAsset),
    Model(Box<ModelSource>),
}

impl AssetResource {
    pub fn model(bytes: Vec<u8>) -> EngineResult<Self> {
        Ok(Self::Model(Box::new(ModelSource::new(bytes)?)))
    }

    pub(in crate::assets) fn validate(&self) -> EngineResult<()> {
        match self {
            Self::Mesh(mesh) => {
                mesh.static_occluder()?;
            }
            Self::Material(m)
                if !m.albedo.iter().all(|n| n.is_finite())
                    || !(0.0..=1.0).contains(&m.metallic)
                    || !(0.0..=1.0).contains(&m.roughness)
                    || !m.emission.is_finite()
                    || m.emission < 0. =>
            {
                return Err(error("Invalid material"));
            }
            _ => {}
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Payload<V, I> {
    Mesh {
        vertices: V,
        indices: I,
        #[serde(default)]
        occluder: bool,
    },
    Material(Material),
    Rgba8 {
        size: [u32; 2],
        pixels: String,
    },
    Gltf {
        source: String,
    },
}

impl Serialize for AssetResource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::Error;
        self.validate().map_err(S::Error::custom)?;
        let payload = match self {
            Self::Mesh(mesh) => Payload::Mesh {
                vertices: mesh.vertices(),
                indices: mesh.indices(),
                occluder: mesh.static_occluder().map_err(S::Error::custom)?,
            },
            Self::Material(m) => Payload::Material(*m),
            Self::Texture(t) => Payload::Rgba8 {
                size: t.size(),
                pixels: STANDARD.encode(t.pixels()),
            },
            Self::Model(source) => Payload::Gltf {
                source: STANDARD.encode(source.bytes()),
            },
        };
        payload.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for AssetResource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let payload = Payload::<Vec<Vertex>, Vec<u32>>::deserialize(deserializer)?;
        let resource = match payload {
            Payload::Mesh {
                vertices,
                indices,
                occluder,
            } => {
                let mesh = if indices.is_empty() {
                    Mesh::new(vertices)
                } else {
                    Mesh::from_indexed_vertices(vertices, indices)
                }
                .map_err(D::Error::custom)?;
                Self::Mesh(mesh.with_occluder(occluder))
            }
            Payload::Material(m) => Self::Material(m),
            Payload::Rgba8 { size, pixels } => Self::Texture(
                TextureAsset::from_rgba8(size, STANDARD.decode(pixels).map_err(D::Error::custom)?)
                    .map_err(D::Error::custom)?,
            ),
            Payload::Gltf { source } => {
                Self::model(STANDARD.decode(source).map_err(D::Error::custom)?)
                    .map_err(D::Error::custom)?
            }
        };
        resource.validate().map_err(D::Error::custom)?;
        Ok(resource)
    }
}
