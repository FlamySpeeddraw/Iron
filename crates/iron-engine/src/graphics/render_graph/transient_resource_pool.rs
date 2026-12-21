use super::{
    CompiledRenderGraph, RenderGraphError, RenderGraphId, RenderGraphResult,
    RenderResourceDescriptor, RenderResourceId,
};

#[derive(Debug)]
pub struct TransientResourcePool<T> {
    graph: Option<RenderGraphId>,
    revision: u64,
    framebuffer_size: (u32, u32),
    slots: Vec<T>,
}

impl<T> Default for TransientResourcePool<T> {
    fn default() -> Self {
        Self {
            graph: None,
            revision: 0,
            framebuffer_size: (0, 0),
            slots: Vec::new(),
        }
    }
}

impl<T> TransientResourcePool<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allocation_count(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub fn framebuffer_size(&self) -> (u32, u32) {
        self.framebuffer_size
    }

    pub fn is_current(&self, compiled: &CompiledRenderGraph, width: u32, height: u32) -> bool {
        self.graph == Some(compiled.graph())
            && self.revision == compiled.revision()
            && self.framebuffer_size == (width, height)
            && self.slots.len() == compiled.allocation_count()
    }

    pub fn prepare<A, D>(
        &mut self,
        compiled: &CompiledRenderGraph,
        width: u32,
        height: u32,
        mut allocate: A,
        mut destroy: D,
    ) -> RenderGraphResult<()>
    where
        A: FnMut(RenderResourceDescriptor, Option<(u32, u32)>) -> RenderGraphResult<T>,
        D: FnMut(T),
    {
        if width == 0 || height == 0 {
            return Err(RenderGraphError::InvalidFramebufferSize);
        }

        if self.is_current(compiled, width, height) {
            return Ok(());
        }

        let mut new_slots = Vec::with_capacity(compiled.allocation_count());

        for allocation in compiled.allocations() {
            let descriptor = allocation.descriptor();

            let size = if descriptor.kind().is_image() {
                match descriptor.resolve_size(width, height) {
                    Some(size) => Some(size),
                    None => {
                        for resource in new_slots.drain(..) {
                            destroy(resource);
                        }

                        return Err(RenderGraphError::InvalidFramebufferSize);
                    }
                }
            } else {
                None
            };

            match allocate(descriptor, size) {
                Ok(resource) => new_slots.push(resource),
                Err(error) => {
                    for resource in new_slots.drain(..) {
                        destroy(resource);
                    }

                    return Err(error);
                }
            }
        }

        let previous_slots = std::mem::replace(&mut self.slots, new_slots);

        self.graph = Some(compiled.graph());
        self.revision = compiled.revision();
        self.framebuffer_size = (width, height);

        for resource in previous_slots {
            destroy(resource);
        }

        Ok(())
    }

    pub fn resource(
        &self,
        compiled: &CompiledRenderGraph,
        resource: RenderResourceId,
        pass_index: usize,
    ) -> Option<&T> {
        if self.graph != Some(compiled.graph()) || self.revision != compiled.revision() {
            return None;
        }

        let interval = compiled.interval(resource)?;

        if !interval.contains(pass_index) {
            return None;
        }

        let slot = compiled.allocation_slot(resource)?;

        self.slots.get(slot)
    }

    pub fn destroy<D>(&mut self, mut destroy: D)
    where
        D: FnMut(T),
    {
        for resource in self.slots.drain(..) {
            destroy(resource);
        }

        self.graph = None;
        self.revision = 0;
        self.framebuffer_size = (0, 0);
    }
}
