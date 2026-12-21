use crate::{ComputeLimits, EngineError, EngineResult, MeshId, VertexArrayId, WorkgroupCount};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrawIndirectCommand {
    pub vertex_count: u32,
    pub instance_count: u32,
    pub first_vertex: u32,
    pub first_instance: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrawIndexedIndirectCommand {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DispatchIndirectCommand {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

mod sealed {
    pub trait Sealed {}
}
pub trait IndirectCommand: sealed::Sealed + Copy {
    type Target: Copy;
    fn rebased_draw(self, _target: Self::Target) -> Option<(MeshId, DrawIndexedIndirectCommand)> {
        None
    }
    fn validate(&self, capacity: u32, limits: ComputeLimits) -> EngineResult<()>;
}
impl sealed::Sealed for DrawIndirectCommand {}
impl sealed::Sealed for DrawIndexedIndirectCommand {}
impl sealed::Sealed for DispatchIndirectCommand {}

fn range(first: u32, count: u32, capacity: u32, base: u32, instances: u32) -> EngineResult<()> {
    if first > capacity || count > capacity - first || base.checked_add(instances).is_none() {
        return Err(EngineError::InvalidGraphicsResource);
    }
    Ok(())
}

impl IndirectCommand for DrawIndirectCommand {
    type Target = VertexArrayId;
    fn validate(&self, capacity: u32, _: ComputeLimits) -> EngineResult<()> {
        range(
            self.first_vertex,
            self.vertex_count,
            capacity,
            self.first_instance,
            self.instance_count,
        )
    }
}
impl IndirectCommand for DrawIndexedIndirectCommand {
    type Target = MeshId;
    fn rebased_draw(self, target: MeshId) -> Option<(MeshId, Self)> {
        (self.base_vertex != 0 && self.index_count != 0).then_some((target, self))
    }
    fn validate(&self, capacity: u32, _: ComputeLimits) -> EngineResult<()> {
        range(
            self.first_index,
            self.index_count,
            capacity,
            self.first_instance,
            self.instance_count,
        )
    }
}
impl IndirectCommand for DispatchIndirectCommand {
    type Target = ();
    fn validate(&self, _: u32, limits: ComputeLimits) -> EngineResult<()> {
        if !limits.supports_dispatch(WorkgroupCount::new(self.x, self.y, self.z)) {
            return Err(EngineError::InvalidWorkgroupCount);
        }
        Ok(())
    }
}
const _: () = {
    assert!(size_of::<DrawIndirectCommand>() == 16);
    assert!(size_of::<DrawIndexedIndirectCommand>() == 20);
    assert!(size_of::<DispatchIndirectCommand>() == 12);
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_and_boundary_draws() {
        assert!(range(3, 0, 3, 0, 0).is_ok());
        assert!(range(1, 2, 3, 0, 1).is_ok());
        assert!(range(1, 3, 3, 0, 1).is_err());
        assert!(range(u32::MAX, 1, 2, 0, 1).is_err());
        assert!(range(0, 1, 1, u32::MAX, 2).is_err());
    }
}
