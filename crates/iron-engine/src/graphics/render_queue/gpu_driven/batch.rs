use crate::{
    Aabb, BufferUsage, ComputeShaderId, DrawIndexedIndirectCommand, EngineError, EngineResult,
    IndirectBuffer, RenderCommand, RenderContext, ShaderStorageBufferId, WorkgroupCount,
};

pub(super) struct Batch {
    pub first: RenderCommand,
    pub start: usize,
    pub count: usize,
    pub source: ShaderStorageBufferId,
    pub flags: ShaderStorageBufferId,
    pub compacted: ShaderStorageBufferId,
    pub draw: IndirectBuffer<DrawIndexedIndirectCommand>,
    bounds: Aabb,
    indices: u32,
    groups: WorkgroupCount,
}
impl Batch {
    pub fn prepare(
        ctx: &mut RenderContext<'_>,
        commands: &[RenderCommand],
        start: usize,
        bounds: Aabb,
        buffers: &mut Vec<ShaderStorageBufferId>,
    ) -> EngineResult<Self> {
        let first = commands[0];
        let count = commands.len();
        let groups = groups(count)?;
        if !ctx.compute_limits().supports_dispatch(groups) {
            return Err(EngineError::InvalidWorkgroupCount);
        }
        let indices = ctx.gpu_draw_index_count(first.mesh)?;
        let size = count
            .checked_mul(64)
            .ok_or(EngineError::InvalidGraphicsResource)?;
        let mut allocate = |size| -> EngineResult<_> {
            let id = ctx.create_shader_storage_buffer(size, BufferUsage::Dynamic)?;
            buffers.push(id);
            Ok(id)
        };
        let source = allocate(size)?;
        let flags = allocate(count * 4)?;
        let compacted = allocate(size)?;
        let matrices: Vec<_> = commands
            .iter()
            .map(|command| command.model_matrix.to_array())
            .collect();
        ctx.update_shader_storage_buffer_f32(source, 0, matrices.as_flattened())?;
        let draw = ctx.create_indexed_indirect_buffer(
            first.mesh,
            &[DrawIndexedIndirectCommand::default()],
            BufferUsage::Dynamic,
        )?;
        buffers.push(draw.storage);
        Ok(Self {
            first,
            start,
            count,
            source,
            flags,
            compacted,
            draw,
            bounds,
            indices,
            groups,
        })
    }
    pub fn reset(&self, ctx: &mut RenderContext<'_>, shader: ComputeShaderId) -> EngineResult<()> {
        ctx.bind_indirect_buffer(self.draw, 3)?;
        ctx.set_compute_uniform_uint(shader, "uIndexCount", self.indices)?;
        ctx.dispatch_compute(shader, 1, 1, 1)
    }
    pub fn cull(&self, ctx: &mut RenderContext<'_>, shader: ComputeShaderId) -> EngineResult<()> {
        ctx.bind_shader_storage_buffer(self.source, 0)?;
        ctx.bind_shader_storage_buffer(self.flags, 1)?;
        ctx.bind_shader_storage_buffer(self.compacted, 2)?;
        ctx.bind_indirect_buffer(self.draw, 3)?;
        ctx.set_compute_uniform_vec3(shader, "uCenter", self.bounds.center().to_array())?;
        ctx.set_compute_uniform_vec3(shader, "uExtents", self.bounds.extents().to_array())?;
        ctx.dispatch_compute_groups(shader, self.groups)
    }
}
fn groups(count: usize) -> EngineResult<WorkgroupCount> {
    let n = u32::try_from(count).map_err(|_| EngineError::InvalidWorkgroupCount)?;
    if n == 0 {
        return Err(EngineError::InvalidWorkgroupCount);
    }
    Ok(WorkgroupCount::one_dimensional(n.div_ceil(64)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounds_up_partial_groups() {
        assert!(groups(0).is_err());
        assert_eq!(groups(1).unwrap().x, 1);
        assert_eq!(groups(64).unwrap().x, 1);
        assert_eq!(groups(65).unwrap().x, 2);
    }
}
