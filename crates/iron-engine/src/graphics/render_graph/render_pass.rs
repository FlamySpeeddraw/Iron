use super::{
    RenderAccessMode, RenderPassDescriptor, RenderPassId, RenderPassKind, RenderResourceAccess,
    RenderResourceId,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderPass {
    id: RenderPassId,
    descriptor: RenderPassDescriptor,
}

impl RenderPass {
    pub(crate) fn new(id: RenderPassId, descriptor: RenderPassDescriptor) -> Self {
        Self { id, descriptor }
    }

    pub const fn id(&self) -> RenderPassId {
        self.id
    }

    pub fn name(&self) -> &str {
        self.descriptor.name()
    }

    pub const fn kind(&self) -> RenderPassKind {
        self.descriptor.kind()
    }

    pub const fn descriptor(&self) -> &RenderPassDescriptor {
        &self.descriptor
    }

    pub fn accesses(&self) -> &[RenderResourceAccess] {
        self.descriptor.accesses()
    }

    pub fn dependencies(&self) -> &[RenderPassId] {
        self.descriptor.dependencies()
    }

    pub fn access_count(&self) -> usize {
        self.descriptor.access_count()
    }

    pub fn dependency_count(&self) -> usize {
        self.descriptor.dependency_count()
    }

    pub fn read_count(&self) -> usize {
        self.descriptor.read_count()
    }

    pub fn write_count(&self) -> usize {
        self.descriptor.write_count()
    }

    pub fn reads(&self) -> impl Iterator<Item = RenderResourceId> + '_ {
        self.descriptor.reads()
    }

    pub fn writes(&self) -> impl Iterator<Item = RenderResourceId> + '_ {
        self.descriptor.writes()
    }

    pub fn access_mode(&self, resource: RenderResourceId) -> Option<RenderAccessMode> {
        self.descriptor.access_mode(resource)
    }

    pub fn accesses_resource(&self, resource: RenderResourceId) -> bool {
        self.descriptor.accesses_resource(resource)
    }

    pub fn reads_resource(&self, resource: RenderResourceId) -> bool {
        self.descriptor.reads_resource(resource)
    }

    pub fn writes_resource(&self, resource: RenderResourceId) -> bool {
        self.descriptor.writes_resource(resource)
    }

    pub fn depends_on(&self, pass: RenderPassId) -> bool {
        self.descriptor.depends_on(pass)
    }

    pub fn conflicts_with(&self, other: &Self) -> bool {
        self.descriptor.conflicts_with(&other.descriptor)
    }

    pub fn is_valid(&self) -> bool {
        self.descriptor.is_valid()
            && self.descriptor.belongs_to(self.id.owner())
            && !self.descriptor.depends_on(self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RenderGraphId;

    #[test]
    fn valid_pass() {
        let graph = RenderGraphId::new();
        let id = RenderPassId::new(graph, 0);
        let resource = RenderResourceId::new(graph, 0);

        let pass = RenderPass::new(
            id,
            RenderPassDescriptor::graphics("Lighting").write(resource),
        );

        assert_eq!(pass.id(), id);
        assert_eq!(pass.name(), "Lighting");
        assert_eq!(pass.kind(), RenderPassKind::Graphics);
        assert!(pass.writes_resource(resource));
        assert!(pass.is_valid());
    }

    #[test]
    fn self_dependency() {
        let graph = RenderGraphId::new();
        let id = RenderPassId::new(graph, 0);

        let pass = RenderPass::new(
            id,
            RenderPassDescriptor::graphics("Lighting").with_dependency(id),
        );

        assert!(!pass.is_valid());
    }

    #[test]
    fn foreign_resource() {
        let first = RenderGraphId::new();
        let second = RenderGraphId::new();

        let id = RenderPassId::new(first, 0);
        let resource = RenderResourceId::new(second, 0);

        let pass = RenderPass::new(
            id,
            RenderPassDescriptor::graphics("Lighting").read(resource),
        );

        assert!(!pass.is_valid());
    }

    #[test]
    fn invalid_descriptor() {
        let graph = RenderGraphId::new();
        let id = RenderPassId::new(graph, 0);

        let pass = RenderPass::new(id, RenderPassDescriptor::graphics(""));

        assert!(!pass.is_valid());
    }
}
