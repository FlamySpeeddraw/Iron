use super::{RenderAccessMode, RenderGraphId, RenderResourceId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderResourceAccess {
    resource: RenderResourceId,
    mode: RenderAccessMode,
}

impl RenderResourceAccess {
    pub const fn new(resource: RenderResourceId, mode: RenderAccessMode) -> Self {
        Self { resource, mode }
    }

    pub const fn read(resource: RenderResourceId) -> Self {
        Self::new(resource, RenderAccessMode::Read)
    }

    pub const fn write(resource: RenderResourceId) -> Self {
        Self::new(resource, RenderAccessMode::Write)
    }

    pub const fn read_write(resource: RenderResourceId) -> Self {
        Self::new(resource, RenderAccessMode::ReadWrite)
    }

    pub const fn resource(self) -> RenderResourceId {
        self.resource
    }

    pub const fn mode(self) -> RenderAccessMode {
        self.mode
    }

    pub const fn is_read(self) -> bool {
        self.mode.is_read()
    }

    pub const fn is_write(self) -> bool {
        self.mode.is_write()
    }

    pub const fn is_read_only(self) -> bool {
        self.mode.is_read_only()
    }

    pub const fn is_write_only(self) -> bool {
        self.mode.is_write_only()
    }

    pub const fn is_read_write(self) -> bool {
        self.mode.is_read_write()
    }

    pub fn belongs_to(self, graph: RenderGraphId) -> bool {
        self.resource.belongs_to(graph)
    }

    pub fn references(self, resource: RenderResourceId) -> bool {
        self.resource == resource
    }

    pub fn conflicts_with(self, other: Self) -> bool {
        self.resource == other.resource && self.mode.conflicts_with(other.mode)
    }

    pub fn merge(self, other: Self) -> Option<Self> {
        if self.resource != other.resource {
            return None;
        }

        Some(Self::new(self.resource, self.mode.merge(other.mode)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_access_modes() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let read = RenderResourceAccess::read(resource);
        let write = RenderResourceAccess::write(resource);
        let read_write = RenderResourceAccess::read_write(resource);

        assert!(read.is_read_only());
        assert!(write.is_write_only());
        assert!(read_write.is_read_write());

        assert_eq!(read.resource(), resource);
        assert_eq!(write.resource(), resource);
        assert_eq!(read_write.resource(), resource);
    }

    #[test]
    fn resource_ownership() {
        let first = RenderGraphId::new();
        let second = RenderGraphId::new();

        let resource = RenderResourceId::new(first, 0);
        let access = RenderResourceAccess::read(resource);

        assert!(access.belongs_to(first));
        assert!(!access.belongs_to(second));
    }

    #[test]
    fn same_resource_conflicts() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let read = RenderResourceAccess::read(resource);
        let write = RenderResourceAccess::write(resource);

        assert!(!read.conflicts_with(read));
        assert!(read.conflicts_with(write));
        assert!(write.conflicts_with(read));
        assert!(write.conflicts_with(write));
    }

    #[test]
    fn different_resources_do_not_conflict() {
        let graph = RenderGraphId::new();

        let first = RenderResourceId::new(graph, 0);
        let second = RenderResourceId::new(graph, 1);

        let read = RenderResourceAccess::read(first);
        let write = RenderResourceAccess::write(second);

        assert!(!read.conflicts_with(write));
    }

    #[test]
    fn merge_same_resource() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let read = RenderResourceAccess::read(resource);
        let write = RenderResourceAccess::write(resource);

        assert_eq!(
            read.merge(write),
            Some(RenderResourceAccess::read_write(resource)),
        );
    }

    #[test]
    fn cannot_merge_different_resources() {
        let graph = RenderGraphId::new();

        let first = RenderResourceId::new(graph, 0);
        let second = RenderResourceId::new(graph, 1);

        let read = RenderResourceAccess::read(first);
        let write = RenderResourceAccess::write(second);

        assert_eq!(read.merge(write), None);
    }

    #[test]
    fn different_graph_resources() {
        let first = RenderGraphId::new();
        let second = RenderGraphId::new();

        let first_resource = RenderResourceId::new(first, 0);
        let second_resource = RenderResourceId::new(second, 0);

        let read = RenderResourceAccess::read(first_resource);
        let write = RenderResourceAccess::write(second_resource);

        assert!(!read.conflicts_with(write));
        assert_eq!(read.merge(write), None);
    }
}
