mod animation;
pub(super) mod data;
mod material;
mod model;
mod primitive;
mod rig;
#[cfg(test)]
mod tests;
mod texture;

use crate::{EngineError, EngineResult};
pub use animation::ImportedAnimation;
pub use material::{ImportedMaterial, TextureSlot};
pub use model::ImportedModel;
pub use primitive::ImportedPrimitive;
pub use rig::ImportedSkin;
pub use texture::{ImportedTexture, TextureAsset};

fn err(reason: impl std::fmt::Display) -> EngineError {
    EngineError(format!("Asset import: {reason}"))
}
