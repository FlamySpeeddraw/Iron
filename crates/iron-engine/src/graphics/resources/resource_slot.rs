use super::ResourceMetadata;

pub(crate) struct ResourceSlot<T> {
    pub(crate) generation: u64,
    pub(crate) metadata: Option<ResourceMetadata>,
    pub(crate) value: Option<T>,
}

impl<T> ResourceSlot<T> {
    pub(crate) fn new(value: T, metadata: ResourceMetadata) -> Self {
        Self {
            generation: 0,
            metadata: Some(metadata),
            value: Some(value),
        }
    }
}
