#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceState {
    Undefined,
    UniformRead,
    StorageRead,
    StorageWrite,
    TextureRead,
    ImageWrite,
    RenderTarget,
    BufferCopyRead,
    BufferCopyWrite,
    TextureCopyRead,
    TextureCopyWrite,
    VertexRead,
    IndexRead,
    IndirectRead,
    Present,
}
impl ResourceState {
    pub const fn writes(self) -> bool {
        matches!(
            self,
            Self::StorageWrite
                | Self::ImageWrite
                | Self::RenderTarget
                | Self::BufferCopyWrite
                | Self::TextureCopyWrite
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResourceBarrier {
    pub before: ResourceState,
    pub after: ResourceState,
}
impl ResourceBarrier {
    pub const fn new(before: ResourceState, after: ResourceState) -> Self {
        Self { before, after }
    }
    pub const fn requires_ordering(self) -> bool {
        !matches!(self.before, ResourceState::Undefined)
            && (self.before.writes() || self.after.writes())
    }
}
