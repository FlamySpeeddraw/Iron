use std::collections::BTreeMap;

use super::{
    RenderGraphError, RenderGraphId, RenderGraphResult, RenderPass, RenderPassDescriptor,
    RenderPassId, RenderResource, RenderResourceDescriptor, RenderResourceId,
};

#[derive(Debug)]
pub struct RenderGraph {
    id: RenderGraphId,
    name: String,
    revision: u64,
    next_resource_id: u64,
    next_pass_id: u64,
    resources: BTreeMap<RenderResourceId, RenderResource>,
    passes: BTreeMap<RenderPassId, RenderPass>,
}

impl Default for RenderGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderGraph {
    pub fn new() -> Self {
        Self::with_name("Render Graph")
    }

    pub fn with_name(name: impl Into<String>) -> Self {
        Self {
            id: RenderGraphId::new(),
            name: name.into(),
            revision: 0,
            next_resource_id: 0,
            next_pass_id: 0,
            resources: BTreeMap::new(),
            passes: BTreeMap::new(),
        }
    }

    pub const fn id(&self) -> RenderGraphId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn resource_count(&self) -> usize {
        self.resources.len()
    }

    pub fn pass_count(&self) -> usize {
        self.passes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.resources.is_empty() && self.passes.is_empty()
    }

    pub fn resources(&self) -> impl Iterator<Item = &RenderResource> + '_ {
        self.resources.values()
    }

    pub fn passes(&self) -> impl Iterator<Item = &RenderPass> + '_ {
        self.passes.values()
    }

    pub fn resource(&self, id: RenderResourceId) -> Option<&RenderResource> {
        self.resources.get(&id)
    }

    pub fn pass(&self, id: RenderPassId) -> Option<&RenderPass> {
        self.passes.get(&id)
    }

    pub fn find_resource(&self, name: &str) -> Option<RenderResourceId> {
        self.resources()
            .find(|resource| resource.name() == name)
            .map(RenderResource::id)
    }

    pub fn find_pass(&self, name: &str) -> Option<RenderPassId> {
        self.passes()
            .find(|pass| pass.name() == name)
            .map(RenderPass::id)
    }

    pub fn contains_resource(&self, id: RenderResourceId) -> bool {
        self.resources.contains_key(&id)
    }

    pub fn contains_pass(&self, id: RenderPassId) -> bool {
        self.passes.contains_key(&id)
    }

    fn increment_revision(&mut self) -> RenderGraphResult<()> {
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or(RenderGraphError::RevisionOverflow)?;

        Ok(())
    }

    pub fn add_resource(
        &mut self,
        name: impl Into<String>,
        descriptor: RenderResourceDescriptor,
    ) -> RenderGraphResult<RenderResourceId> {
        let name = name.into();

        if name.trim().is_empty() {
            return Err(RenderGraphError::InvalidName);
        }

        if !descriptor.is_valid() {
            return Err(RenderGraphError::InvalidResourceDescriptor);
        }

        if self.find_resource(&name).is_some() {
            return Err(RenderGraphError::DuplicateName(name));
        }

        let next = self
            .next_resource_id
            .checked_add(1)
            .ok_or(RenderGraphError::IdentifierOverflow)?;

        let id = RenderResourceId::new(self.id, self.next_resource_id);

        self.increment_revision()?;
        self.next_resource_id = next;

        self.resources
            .insert(id, RenderResource::new(id, name, descriptor));

        Ok(id)
    }

    fn validate_pass_descriptor(
        &self,
        id: RenderPassId,
        descriptor: &RenderPassDescriptor,
    ) -> RenderGraphResult<()> {
        if !descriptor.is_valid() {
            return Err(RenderGraphError::InvalidPassDescriptor);
        }

        for access in descriptor.accesses() {
            if !self.contains_resource(access.resource()) {
                return Err(RenderGraphError::ResourceNotFound(access.resource()));
            }
        }

        for dependency in descriptor.dependencies() {
            if *dependency == id {
                return Err(RenderGraphError::SelfDependency(id));
            }

            if !self.contains_pass(*dependency) {
                return Err(RenderGraphError::PassNotFound(*dependency));
            }
        }

        Ok(())
    }

    pub fn add_pass(
        &mut self,
        descriptor: RenderPassDescriptor,
    ) -> RenderGraphResult<RenderPassId> {
        let id = RenderPassId::new(self.id, self.next_pass_id);

        self.validate_pass_descriptor(id, &descriptor)?;

        if self.find_pass(descriptor.name()).is_some() {
            return Err(RenderGraphError::DuplicateName(
                descriptor.name().to_owned(),
            ));
        }

        let next = self
            .next_pass_id
            .checked_add(1)
            .ok_or(RenderGraphError::IdentifierOverflow)?;

        self.increment_revision()?;
        self.next_pass_id = next;

        self.passes.insert(id, RenderPass::new(id, descriptor));

        Ok(id)
    }

    pub fn replace_pass(
        &mut self,
        id: RenderPassId,
        descriptor: RenderPassDescriptor,
    ) -> RenderGraphResult<()> {
        if !self.contains_pass(id) {
            return Err(RenderGraphError::PassNotFound(id));
        }

        self.validate_pass_descriptor(id, &descriptor)?;

        if self
            .passes()
            .any(|pass| pass.id() != id && pass.name() == descriptor.name())
        {
            return Err(RenderGraphError::DuplicateName(
                descriptor.name().to_owned(),
            ));
        }

        self.increment_revision()?;

        self.passes.insert(id, RenderPass::new(id, descriptor));

        Ok(())
    }

    pub fn replace_resource_descriptor(
        &mut self,
        id: RenderResourceId,
        descriptor: RenderResourceDescriptor,
    ) -> RenderGraphResult<()> {
        if !descriptor.is_valid() {
            return Err(RenderGraphError::InvalidResourceDescriptor);
        }

        let name = self
            .resource(id)
            .ok_or(RenderGraphError::ResourceNotFound(id))?
            .name()
            .to_owned();

        self.increment_revision()?;

        self.resources
            .insert(id, RenderResource::new(id, name, descriptor));

        Ok(())
    }

    pub fn remove_pass(&mut self, id: RenderPassId) -> RenderGraphResult<RenderPass> {
        if !self.contains_pass(id) {
            return Err(RenderGraphError::PassNotFound(id));
        }

        if self.passes().any(|pass| pass.depends_on(id)) {
            return Err(RenderGraphError::PassInUse(id));
        }

        self.increment_revision()?;

        self.passes
            .remove(&id)
            .ok_or(RenderGraphError::PassNotFound(id))
    }

    pub fn remove_resource(&mut self, id: RenderResourceId) -> RenderGraphResult<RenderResource> {
        if !self.contains_resource(id) {
            return Err(RenderGraphError::ResourceNotFound(id));
        }

        if self.passes().any(|pass| pass.accesses_resource(id)) {
            return Err(RenderGraphError::ResourceInUse(id));
        }

        self.increment_revision()?;

        self.resources
            .remove(&id)
            .ok_or(RenderGraphError::ResourceNotFound(id))
    }

    pub fn clear(&mut self) -> RenderGraphResult<()> {
        self.increment_revision()?;

        self.passes.clear();
        self.resources.clear();

        Ok(())
    }
}
