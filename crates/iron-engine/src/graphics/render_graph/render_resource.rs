use super::{
    RenderResourceDescriptor, RenderResourceId, RenderResourceKind, RenderResourceLifetime,
};

#[derive(Debug, Clone, PartialEq)]
pub struct RenderResource {
    id: RenderResourceId,
    name: String,
    descriptor: RenderResourceDescriptor,
}

impl RenderResource {
    pub(crate) fn new(
        id: RenderResourceId,
        name: impl Into<String>,
        descriptor: RenderResourceDescriptor,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            descriptor,
        }
    }

    pub const fn id(&self) -> RenderResourceId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn descriptor(&self) -> RenderResourceDescriptor {
        self.descriptor
    }

    pub const fn kind(&self) -> RenderResourceKind {
        self.descriptor.kind()
    }

    pub const fn lifetime(&self) -> RenderResourceLifetime {
        self.descriptor.lifetime()
    }

    pub const fn is_external(&self) -> bool {
        self.descriptor.is_external()
    }

    pub const fn is_persistent(&self) -> bool {
        self.descriptor.is_persistent()
    }

    pub const fn is_transient(&self) -> bool {
        self.descriptor.is_transient()
    }

    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty() && self.descriptor.is_valid()
    }
}
