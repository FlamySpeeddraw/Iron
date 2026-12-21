use super::batch::Batch;
use crate::{
    Aabb, BufferUsage, ComputeShaderId, EngineError, EngineResult, Frustum, Matrix4, MeshId,
    RenderBatcher, RenderContext, RenderQueue, RenderQueueExecutor, ShaderStorageBufferId,
};

pub struct GpuDrivenQueue {
    batches: Vec<Batch>,
    buffers: Vec<ShaderStorageBufferId>,
    planes: ShaderStorageBufferId,
    reset: ComputeShaderId,
    cull: ComputeShaderId,
    count: usize,
    ready: bool,
}
impl GpuDrivenQueue {
    pub fn prepare(
        ctx: &mut RenderContext<'_>,
        queue: &mut RenderQueue,
        mut bounds: impl FnMut(MeshId) -> EngineResult<Aabb>,
    ) -> EngineResult<Self> {
        let caps = ctx.indirect_capabilities();
        if !caps.draw
            || !caps.dispatch
            || !ctx.capabilities().supports_ssbo
            || ctx.capabilities().max_shader_storage_buffer_bindings < 5
            || !ctx.compute_limits().supports_local_size([64, 1, 1])
        {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "GPU-driven rendering",
            });
        }
        if queue.is_empty() {
            return Err(EngineError::InvalidGraphicsResource);
        }
        for command in queue.commands() {
            if !command.phase.supports_batching()
                || command.render_state.blend_mode != crate::BlendMode::Disabled
            {
                return Err(EngineError::UnsupportedGraphicsFeature {
                    feature: "Order-dependent GPU compaction",
                });
            }
            validate_matrix(command.model_matrix)?;
        }
        queue.sort();
        let mut batcher = RenderBatcher::new();
        batcher.build(queue);
        let reset = ctx.create_compute_shader(include_str!("reset.comp"))?;
        let cull = match ctx.create_compute_shader(include_str!("cull.comp")) {
            Ok(id) => id,
            Err(error) => {
                let _ = ctx.delete_compute_shader(reset);
                return Err(error);
            }
        };
        let mut buffers = Vec::with_capacity(1 + batcher.len() * 4);
        let mut batches = Vec::with_capacity(batcher.len());
        let result = (|| {
            let planes = ctx.create_shader_storage_buffer(96, BufferUsage::Stream)?;
            buffers.push(planes);
            ctx.set_compute_uniform_float(cull, "uEpsilon", Frustum::EPSILON)?;
            for batch in batcher.batches() {
                let commands = batch
                    .commands(queue)
                    .ok_or(EngineError::InvalidGraphicsResource)?;
                let first = &commands[0];
                RenderQueueExecutor::validate_command(ctx, first)?;
                ctx.bind_visible_instances(first.shader)?;
                let local = bounds(first.mesh)?;
                batches.push(Batch::prepare(
                    ctx,
                    commands,
                    batch.start(),
                    local,
                    &mut buffers,
                )?);
            }
            Ok(planes)
        })();
        match result {
            Ok(planes) => Ok(Self {
                batches,
                buffers,
                planes,
                reset,
                cull,
                count: queue.len(),
                ready: false,
            }),
            Err(error) => {
                let _ = release(ctx, &mut buffers, reset, cull);
                Err(error)
            }
        }
    }
    pub fn batch_count(&self) -> usize {
        self.batches.len()
    }
    pub fn instance_count(&self) -> usize {
        self.count
    }
    pub fn update_transform(
        &mut self,
        ctx: &mut RenderContext<'_>,
        index: usize,
        matrix: Matrix4,
    ) -> EngineResult<()> {
        validate_matrix(matrix)?;
        if index >= self.count {
            return Err(EngineError::InvalidGraphicsResource);
        }
        let batch = &self.batches[self.batches.partition_point(|b| b.start + b.count <= index)];
        ctx.update_shader_storage_buffer_f32(
            batch.source,
            (index - batch.start) * 64,
            &matrix.to_array(),
        )?;
        self.ready = false;
        Ok(())
    }
    pub fn execute(&mut self, ctx: &mut RenderContext<'_>, frustum: &Frustum) -> EngineResult<()> {
        self.ready = false;
        let planes = frustum.planes().map(|plane| {
            let [x, y, z] = plane.normal().to_array();
            [x, y, z, plane.distance()]
        });
        ctx.update_shader_storage_buffer_f32(self.planes, 0, planes.as_flattened())?;
        ctx.with_storage_bindings([0, 1, 2, 3, 4], |ctx| {
            ctx.shader_storage_barrier()?;
            for batch in &self.batches {
                batch.reset(ctx, self.reset)?;
            }
            ctx.shader_storage_barrier()?;
            ctx.bind_shader_storage_buffer(self.planes, 4)?;
            for batch in &self.batches {
                batch.cull(ctx, self.cull)?;
            }
            ctx.shader_storage_barrier()
        })?;
        ctx.with_storage_bindings([2], |ctx| {
            let mut active = None;
            for batch in &self.batches {
                let cmd = &batch.first;
                RenderQueueExecutor::validate_command(ctx, cmd)?;
                if active != Some(cmd.material) {
                    ctx.apply_material(cmd.material)?;
                    active = Some(cmd.material);
                }
                ctx.bind_shader_storage_buffer(batch.compacted, 2)?;
                ctx.draw_indexed_indirect(cmd.shader, batch.draw, 0, 1)?;
            }
            Ok(())
        })?;
        self.ready = true;
        Ok(())
    }
    pub fn read_visibility(
        &self,
        ctx: &mut RenderContext<'_>,
        output: &mut [u32],
    ) -> EngineResult<()> {
        if !self.ready || output.len() != self.count {
            return Err(EngineError::InvalidGraphicsResource);
        }
        ctx.buffer_update_barrier()?;
        for batch in &self.batches {
            let flags = &mut output[batch.start..batch.start + batch.count];
            let bytes = unsafe {
                std::slice::from_raw_parts_mut(
                    flags.as_mut_ptr().cast(),
                    std::mem::size_of_val(flags),
                )
            };
            ctx.read_shader_storage_buffer(batch.flags, 0, bytes)?;
        }
        Ok(())
    }
    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if self.buffers.is_empty() {
            return Ok(());
        }
        if !ctx.owns_storage(self.planes) {
            return Err(EngineError::InvalidGraphicsResource);
        }
        self.ready = false;
        self.batches.clear();
        self.count = 0;
        release(ctx, &mut self.buffers, self.reset, self.cull)
    }
}
fn release(
    ctx: &mut RenderContext<'_>,
    buffers: &mut Vec<ShaderStorageBufferId>,
    reset: ComputeShaderId,
    cull: ComputeShaderId,
) -> EngineResult<()> {
    let mut result = Ok(());
    for id in buffers.drain(..) {
        result = result.and(ctx.delete_shader_storage_buffer(id));
    }
    result
        .and(ctx.delete_compute_shader(cull))
        .and(ctx.delete_compute_shader(reset))
}
fn validate_matrix(matrix: Matrix4) -> EngineResult<()> {
    if !matrix.is_affine() {
        return Err(EngineError::InvalidGraphicsResource);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_finite_affine_instance_transforms() {
        assert!(validate_matrix(Matrix4::IDENTITY).is_ok());
        assert!(validate_matrix(Matrix4::perspective(1.0, 1.0, 0.1, 100.0).unwrap()).is_err());
        let mut invalid = Matrix4::IDENTITY.to_array();
        invalid[12] = f32::NAN;
        assert!(validate_matrix(Matrix4::from_array(invalid)).is_err());
    }
}
