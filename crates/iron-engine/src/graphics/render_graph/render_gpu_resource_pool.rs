use crate::RenderContext;

use super::{
    CompiledRenderGraph, RenderGraphError, RenderGraphId, RenderGraphResult,
    RenderPhysicalResource, RenderResourceDescriptor, RenderResourceId,
};

#[derive(Debug, Clone, Copy, PartialEq)]
struct AllocationKey {
    descriptor: RenderResourceDescriptor,
    size: Option<(u32, u32)>,
    persistent_resource: Option<RenderResourceId>,
}

#[derive(Debug)]
struct AllocationSlot {
    key: AllocationKey,
    resource: RenderPhysicalResource,
}

#[derive(Debug, Default)]
pub struct RenderGpuResourcePool {
    graph: Option<RenderGraphId>,
    revision: u64,
    framebuffer_size: (u32, u32),
    slots: Vec<AllocationSlot>,
    retired: Vec<RenderPhysicalResource>,
    reused_allocations: usize,
    created_allocations: usize,
}

impl RenderGpuResourcePool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allocation_count(&self) -> usize {
        self.slots.len()
    }

    pub fn persistent_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|slot| slot.key.persistent_resource.is_some())
            .count()
    }

    pub fn transient_count(&self) -> usize {
        self.allocation_count() - self.persistent_count()
    }

    pub fn retired_count(&self) -> usize {
        self.retired.len()
    }

    pub const fn reused_allocations(&self) -> usize {
        self.reused_allocations
    }

    pub const fn created_allocations(&self) -> usize {
        self.created_allocations
    }

    pub const fn framebuffer_size(&self) -> (u32, u32) {
        self.framebuffer_size
    }

    pub fn is_current(&self, compiled: &CompiledRenderGraph, width: u32, height: u32) -> bool {
        self.graph == Some(compiled.graph())
            && self.revision == compiled.revision()
            && self.framebuffer_size == (width, height)
            && self.slots.len() == compiled.allocation_count()
            && self.slots.iter().all(|slot| !slot.resource.is_destroyed())
    }

    pub fn collect_retired(&mut self, ctx: &mut RenderContext<'_>) -> RenderGraphResult<()> {
        let mut result = Ok(());

        for resource in &mut self.retired {
            result = result.and(resource.destroy(ctx));
        }

        self.retired.retain(|resource| !resource.is_destroyed());

        result
    }

    fn allocation_keys(
        compiled: &CompiledRenderGraph,
        width: u32,
        height: u32,
    ) -> RenderGraphResult<Vec<AllocationKey>> {
        compiled
            .allocations()
            .iter()
            .map(|allocation| {
                let descriptor = allocation.descriptor();

                let size = if descriptor.kind().is_image() {
                    Some(
                        descriptor
                            .resolve_size(width, height)
                            .ok_or(RenderGraphError::InvalidFramebufferSize)?,
                    )
                } else {
                    None
                };

                let persistent_resource = if descriptor.is_persistent() {
                    let resources = allocation.resources();

                    if resources.len() != 1 {
                        return Err(RenderGraphError::InvalidAllocation);
                    }

                    Some(resources[0])
                } else {
                    None
                };

                Ok(AllocationKey {
                    descriptor,
                    size,
                    persistent_resource,
                })
            })
            .collect()
    }

    pub fn prepare(
        &mut self,
        ctx: &mut RenderContext<'_>,
        compiled: &CompiledRenderGraph,
        width: u32,
        height: u32,
    ) -> RenderGraphResult<()> {
        self.reused_allocations = 0;
        self.created_allocations = 0;

        if width == 0 || height == 0 {
            return Err(RenderGraphError::InvalidFramebufferSize);
        }

        self.collect_retired(ctx)?;

        if self.is_current(compiled, width, height) {
            self.reused_allocations = self.slots.len();

            return Ok(());
        }

        let keys = Self::allocation_keys(compiled, width, height)?;

        let same_graph = self.graph == Some(compiled.graph());

        let mut used = vec![false; self.slots.len()];
        let mut reuse_indices = Vec::with_capacity(keys.len());
        let mut created = Vec::with_capacity(keys.len());

        for key in &keys {
            let existing = if same_graph {
                self.slots.iter().enumerate().position(|(index, slot)| {
                    !used[index] && slot.key == *key && !slot.resource.is_destroyed()
                })
            } else {
                None
            };

            if let Some(index) = existing {
                used[index] = true;

                reuse_indices.push(Some(index));
                created.push(None);

                continue;
            }

            match RenderPhysicalResource::allocate(ctx, key.descriptor, key.size) {
                Ok(resource) => {
                    reuse_indices.push(None);
                    created.push(Some(resource));
                }
                Err(error) => {
                    self.retired.extend(created.into_iter().flatten());

                    let _ = self.collect_retired(ctx);

                    return Err(error);
                }
            }
        }

        let mut previous: Vec<_> = std::mem::take(&mut self.slots)
            .into_iter()
            .map(Some)
            .collect();

        let mut slots = Vec::with_capacity(keys.len());

        for ((key, existing), resource) in keys.into_iter().zip(reuse_indices).zip(created) {
            if let Some(index) = existing {
                let slot = previous[index].take().expect("Missing reusable allocation");

                slots.push(slot);

                self.reused_allocations += 1;
            } else {
                slots.push(AllocationSlot {
                    key,
                    resource: resource.expect("Missing new allocation"),
                });

                self.created_allocations += 1;
            }
        }

        self.retired
            .extend(previous.into_iter().flatten().map(|slot| slot.resource));

        self.slots = slots;
        self.graph = Some(compiled.graph());
        self.revision = compiled.revision();
        self.framebuffer_size = (width, height);

        self.collect_retired(ctx)
    }

    pub fn resource(
        &self,
        compiled: &CompiledRenderGraph,
        id: RenderResourceId,
        pass_index: usize,
    ) -> Option<&RenderPhysicalResource> {
        if self.graph != Some(compiled.graph()) || self.revision != compiled.revision() {
            return None;
        }

        let interval = compiled.interval(id)?;

        if !interval.contains(pass_index) {
            return None;
        }

        let slot = compiled.allocation_slot(id)?;

        self.slots
            .get(slot)
            .map(|slot| &slot.resource)
            .filter(|resource| !resource.is_destroyed())
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> RenderGraphResult<()> {
        self.retired
            .extend(self.slots.drain(..).map(|slot| slot.resource));

        self.graph = None;
        self.revision = 0;
        self.framebuffer_size = (0, 0);
        self.reused_allocations = 0;
        self.created_allocations = 0;

        self.collect_retired(ctx)
    }
}
