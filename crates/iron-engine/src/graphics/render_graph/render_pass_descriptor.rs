use super::{
    RenderAccessMode, RenderGraphId, RenderPassId, RenderPassKind, RenderResourceAccess,
    RenderResourceId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageRegion {
    pub origin: [u32; 2],
    pub extent: [u32; 2],
}
impl ImageRegion {
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            origin: [x, y],
            extent: [width, height],
        }
    }
    pub fn fits(self, width: u32, height: u32) -> bool {
        self.origin
            .into_iter()
            .zip(self.extent)
            .zip([width, height])
            .all(|((start, size), limit)| {
                size > 0 && start.checked_add(size).is_some_and(|end| end <= limit)
            })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeometryDraw {
    pub vertices: u32,
    pub instances: u32,
    pub first_vertex: u32,
    pub first_instance: u32,
}
impl GeometryDraw {
    pub const fn new(vertices: u32, instances: u32) -> Self {
        Self {
            vertices,
            instances,
            first_vertex: 0,
            first_instance: 0,
        }
    }
    pub fn is_valid(self) -> bool {
        self.vertices != 0
            && self.instances != 0
            && self.first_vertex.checked_add(self.vertices - 1).is_some()
            && self
                .first_instance
                .checked_add(self.instances - 1)
                .is_some()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderPassDescriptor {
    name: String,
    regions: Option<[ImageRegion; 2]>,
    pub(crate) history: bool,
    pub(crate) alpha_indirect: Option<usize>,
    draw: Option<GeometryDraw>,
    kind: RenderPassKind,
    accesses: Vec<RenderResourceAccess>,
    dependencies: Vec<RenderPassId>,
}

impl RenderPassDescriptor {
    pub fn new(name: impl Into<String>, kind: RenderPassKind) -> Self {
        Self {
            name: name.into(),
            regions: None,
            history: false,
            alpha_indirect: None,
            draw: None,
            kind,
            accesses: Vec::new(),
            dependencies: Vec::new(),
        }
    }

    pub fn with_transfer_regions(mut self, source: ImageRegion, destination: ImageRegion) -> Self {
        self.regions = Some([source, destination]);
        self
    }
    pub fn transfer_regions(&self) -> Option<[ImageRegion; 2]> {
        self.regions
    }
    pub fn with_geometry(mut self, draw: GeometryDraw) -> Self {
        self.draw = Some(draw);
        self
    }
    pub fn geometry(&self) -> Option<GeometryDraw> {
        self.draw
    }
    pub fn graphics(name: impl Into<String>) -> Self {
        Self::new(name, RenderPassKind::Graphics)
    }

    pub fn compute(name: impl Into<String>) -> Self {
        Self::new(name, RenderPassKind::Compute)
    }

    pub fn transfer(name: impl Into<String>) -> Self {
        Self::new(name, RenderPassKind::Transfer)
    }

    pub fn present(name: impl Into<String>) -> Self {
        Self::new(name, RenderPassKind::Present)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn kind(&self) -> RenderPassKind {
        self.kind
    }

    pub fn accesses(&self) -> &[RenderResourceAccess] {
        &self.accesses
    }

    pub fn dependencies(&self) -> &[RenderPassId] {
        &self.dependencies
    }

    pub fn access_count(&self) -> usize {
        self.accesses.len()
    }

    pub fn dependency_count(&self) -> usize {
        self.dependencies.len()
    }

    pub fn read_count(&self) -> usize {
        self.accesses
            .iter()
            .filter(|access| access.is_read())
            .count()
    }

    pub fn write_count(&self) -> usize {
        self.accesses
            .iter()
            .filter(|access| access.is_write())
            .count()
    }

    pub fn reads(&self) -> impl Iterator<Item = RenderResourceId> + '_ {
        self.accesses
            .iter()
            .filter(|access| access.is_read())
            .map(|access| access.resource())
    }

    pub fn writes(&self) -> impl Iterator<Item = RenderResourceId> + '_ {
        self.accesses
            .iter()
            .filter(|access| access.is_write())
            .map(|access| access.resource())
    }

    pub fn access_mode(&self, resource: RenderResourceId) -> Option<RenderAccessMode> {
        self.accesses
            .iter()
            .find(|access| access.references(resource))
            .map(|access| access.mode())
    }

    pub fn accesses_resource(&self, resource: RenderResourceId) -> bool {
        self.access_mode(resource).is_some()
    }

    pub fn reads_resource(&self, resource: RenderResourceId) -> bool {
        self.access_mode(resource)
            .is_some_and(RenderAccessMode::is_read)
    }

    pub fn writes_resource(&self, resource: RenderResourceId) -> bool {
        self.access_mode(resource)
            .is_some_and(RenderAccessMode::is_write)
    }

    pub fn depends_on(&self, pass: RenderPassId) -> bool {
        self.dependencies.contains(&pass)
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn with_kind(mut self, kind: RenderPassKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn with_access(mut self, access: RenderResourceAccess) -> Self {
        self.add_access(access);
        self
    }

    pub fn with_accesses(
        mut self,
        accesses: impl IntoIterator<Item = RenderResourceAccess>,
    ) -> Self {
        for access in accesses {
            self.add_access(access);
        }

        self
    }

    pub fn read(self, resource: RenderResourceId) -> Self {
        self.with_access(RenderResourceAccess::read(resource))
    }

    pub fn write(self, resource: RenderResourceId) -> Self {
        self.with_access(RenderResourceAccess::write(resource))
    }

    pub fn read_write(self, resource: RenderResourceId) -> Self {
        self.with_access(RenderResourceAccess::read_write(resource))
    }

    pub fn with_dependency(mut self, pass: RenderPassId) -> Self {
        self.add_dependency(pass);
        self
    }

    pub fn with_dependencies(mut self, passes: impl IntoIterator<Item = RenderPassId>) -> Self {
        for pass in passes {
            self.add_dependency(pass);
        }

        self
    }

    pub fn add_access(&mut self, access: RenderResourceAccess) {
        if let Some(existing) = self
            .accesses
            .iter_mut()
            .find(|existing| existing.references(access.resource()))
        {
            *existing = RenderResourceAccess::new(
                existing.resource(),
                existing.mode().merge(access.mode()),
            );
        } else {
            self.accesses.push(access);
        }
    }

    pub fn remove_access(&mut self, resource: RenderResourceId) -> bool {
        let previous_count = self.accesses.len();

        self.accesses.retain(|access| !access.references(resource));

        self.accesses.len() != previous_count
    }

    pub fn clear_accesses(&mut self) {
        self.accesses.clear();
    }

    pub fn add_dependency(&mut self, pass: RenderPassId) -> bool {
        if self.dependencies.contains(&pass) {
            return false;
        }

        self.dependencies.push(pass);

        true
    }

    pub fn remove_dependency(&mut self, pass: RenderPassId) -> bool {
        let previous_count = self.dependencies.len();

        self.dependencies.retain(|dependency| *dependency != pass);

        self.dependencies.len() != previous_count
    }

    pub fn clear_dependencies(&mut self) {
        self.dependencies.clear();
    }

    pub fn conflicts_with(&self, other: &Self) -> bool {
        self.accesses.iter().any(|first| {
            other
                .accesses
                .iter()
                .any(|second| first.conflicts_with(*second))
        })
    }

    pub fn belongs_to(&self, graph: RenderGraphId) -> bool {
        self.accesses.iter().all(|access| access.belongs_to(graph))
            && self
                .dependencies
                .iter()
                .all(|dependency| dependency.belongs_to(graph))
    }

    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self
                .draw
                .is_none_or(|d| self.kind.is_graphics() && d.is_valid())
            && self.regions.is_none_or(|r| {
                self.kind.is_transfer() && r.iter().all(|rect| rect.fits(u32::MAX, u32::MAX))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_descriptor() {
        let descriptor = RenderPassDescriptor::graphics("Lighting");

        assert_eq!(descriptor.name(), "Lighting");
        assert_eq!(descriptor.kind(), RenderPassKind::Graphics);
        assert!(descriptor.is_valid());
        assert_eq!(descriptor.access_count(), 0);
        assert_eq!(descriptor.dependency_count(), 0);
    }

    #[test]
    fn invalid_name() {
        assert!(!RenderPassDescriptor::graphics("").is_valid());
        assert!(!RenderPassDescriptor::graphics("   ").is_valid());
    }

    #[test]
    fn resource_accesses() {
        let graph = RenderGraphId::new();
        let input = RenderResourceId::new(graph, 0);
        let output = RenderResourceId::new(graph, 1);

        let descriptor = RenderPassDescriptor::graphics("Lighting")
            .read(input)
            .write(output);

        assert_eq!(descriptor.access_count(), 2);
        assert_eq!(descriptor.read_count(), 1);
        assert_eq!(descriptor.write_count(), 1);

        assert!(descriptor.reads_resource(input));
        assert!(!descriptor.writes_resource(input));
        assert!(descriptor.writes_resource(output));
        assert!(!descriptor.reads_resource(output));

        assert_eq!(descriptor.reads().collect::<Vec<_>>(), vec![input]);
        assert_eq!(descriptor.writes().collect::<Vec<_>>(), vec![output]);
    }

    #[test]
    fn merge_resource_accesses() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let descriptor = RenderPassDescriptor::graphics("Lighting")
            .read(resource)
            .write(resource)
            .read(resource);

        assert_eq!(descriptor.access_count(), 1);
        assert_eq!(descriptor.read_count(), 1);
        assert_eq!(descriptor.write_count(), 1);

        assert_eq!(
            descriptor.access_mode(resource),
            Some(RenderAccessMode::ReadWrite),
        );
    }

    #[test]
    fn remove_resource_access() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let mut descriptor = RenderPassDescriptor::graphics("Lighting").read(resource);

        assert!(descriptor.remove_access(resource));
        assert!(!descriptor.remove_access(resource));
        assert_eq!(descriptor.access_count(), 0);
    }

    #[test]
    fn explicit_dependencies() {
        let graph = RenderGraphId::new();
        let first = RenderPassId::new(graph, 0);
        let second = RenderPassId::new(graph, 1);

        let descriptor = RenderPassDescriptor::graphics("Lighting")
            .with_dependency(first)
            .with_dependency(second)
            .with_dependency(first);

        assert_eq!(descriptor.dependency_count(), 2);
        assert!(descriptor.depends_on(first));
        assert!(descriptor.depends_on(second));
    }

    #[test]
    fn remove_dependency() {
        let graph = RenderGraphId::new();
        let pass = RenderPassId::new(graph, 0);

        let mut descriptor = RenderPassDescriptor::graphics("Lighting").with_dependency(pass);

        assert!(descriptor.remove_dependency(pass));
        assert!(!descriptor.remove_dependency(pass));
        assert_eq!(descriptor.dependency_count(), 0);
    }

    #[test]
    fn graph_ownership() {
        let first = RenderGraphId::new();
        let second = RenderGraphId::new();

        let resource = RenderResourceId::new(first, 0);
        let pass = RenderPassId::new(first, 0);

        let descriptor = RenderPassDescriptor::graphics("Lighting")
            .read(resource)
            .with_dependency(pass);

        assert!(descriptor.belongs_to(first));
        assert!(!descriptor.belongs_to(second));
    }

    #[test]
    fn foreign_dependency() {
        let first = RenderGraphId::new();
        let second = RenderGraphId::new();

        let resource = RenderResourceId::new(first, 0);
        let pass = RenderPassId::new(second, 0);

        let descriptor = RenderPassDescriptor::graphics("Lighting")
            .read(resource)
            .with_dependency(pass);

        assert!(!descriptor.belongs_to(first));
        assert!(!descriptor.belongs_to(second));
    }

    #[test]
    fn conflicting_passes() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let first = RenderPassDescriptor::graphics("Lighting").write(resource);

        let second = RenderPassDescriptor::graphics("Bloom").read(resource);

        assert!(first.conflicts_with(&second));
        assert!(second.conflicts_with(&first));
    }

    #[test]
    fn compatible_passes() {
        let graph = RenderGraphId::new();
        let resource = RenderResourceId::new(graph, 0);

        let first = RenderPassDescriptor::graphics("Lighting").read(resource);

        let second = RenderPassDescriptor::graphics("Skybox").read(resource);

        assert!(!first.conflicts_with(&second));
    }
}
