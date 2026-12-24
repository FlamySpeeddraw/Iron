use super::{BackendResult, GraphicsResourceBackend};
use crate::{SampledTexture, ShaderStorageBufferId, TextureId};

pub enum UploadData<'a> {
    Texture(&'a SampledTexture),
    Storage(&'a [u8]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadedResource {
    Texture(TextureId),
    Storage(ShaderStorageBufferId),
}

pub trait UploadBackend: GraphicsResourceBackend {
    fn begin_upload(&mut self, data: UploadData<'_>) -> BackendResult<()>;
    fn poll_upload(&mut self) -> BackendResult<Option<UploadedResource>>;
    fn texture_bound(&self, id: TextureId) -> bool;
    fn release_stream_texture(&mut self, id: TextureId) -> BackendResult<()>;
    fn cancel_upload(&mut self) -> BackendResult<()>;
}
