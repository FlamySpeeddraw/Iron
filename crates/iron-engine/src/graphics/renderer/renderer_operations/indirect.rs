use super::super::Renderer;
use crate::{
    BufferUsage, ComputeShaderId, DispatchIndirectCommand, DrawIndexedIndirectCommand,
    DrawIndirectCommand, EngineError, EngineResult, IndirectBuffer, IndirectCapabilities,
    IndirectCommand, MeshId, ResourceBarrier, ResourceState, ShaderId, VertexArrayId,
};
use glow::HasContext;

impl Renderer {
    pub(crate) fn indirect_capabilities(&self) -> IndirectCapabilities {
        self.indirect.capabilities
    }
    fn require_indirect(&self, dispatch: bool) -> EngineResult<()> {
        let caps = self.indirect_capabilities();
        if !self.capabilities.supports_ssbo || !(if dispatch { caps.dispatch } else { caps.draw }) {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "Indirect commands",
            });
        }
        Ok(())
    }
    fn validate_commands<C: IndirectCommand>(
        &mut self,
        target: C::Target,
        capacity: u32,
        commands: &[C],
    ) -> EngineResult<()> {
        for &command in commands {
            command.validate(capacity, self.compute_limits)?;
            if let Some((id, draw)) = command.rebased_draw(target) {
                let mesh = self
                    .meshes
                    .get(id)
                    .ok_or(EngineError::InvalidGraphicsResource)?;
                let vertices = self
                    .vertex_arrays
                    .get(mesh.vertex_array())
                    .ok_or(EngineError::InvalidGraphicsResource)?
                    .vertex_count();
                let start = self.profiler.transfer_start();
                mesh.index_buffer().validate_base_vertex(
                    &self.gl,
                    draw.first_index,
                    draw.index_count,
                    draw.base_vertex,
                    vertices as u32,
                )?;
                self.profiler
                    .record_readback(start, draw.index_count as usize * 4);
            }
        }
        Ok(())
    }
    fn allocate_indirect<C: IndirectCommand>(
        &mut self,
        target: C::Target,
        capacity: u32,
        commands: &[C],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<C>> {
        self.validate_commands(target, capacity, commands)?;
        let bytes = IndirectBuffer::<C>::bytes(commands);
        let storage = self.create_shader_storage_buffer(bytes.len(), usage)?;
        if let Err(error) = self.update_shader_storage_buffer(storage, 0, bytes) {
            let _ = self.delete_shader_storage_buffer(storage);
            return Err(error);
        }
        Ok(IndirectBuffer {
            storage,
            target,
            count: commands.len(),
            capacity,
        })
    }
    pub(crate) fn create_draw_indirect_buffer(
        &mut self,
        array: VertexArrayId,
        commands: &[DrawIndirectCommand],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<DrawIndirectCommand>> {
        self.require_indirect(false)?;
        let capacity = self
            .vertex_arrays
            .get(array)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .vertex_count();
        self.allocate_indirect(array, capacity as u32, commands, usage)
    }
    pub(crate) fn create_indexed_indirect_buffer(
        &mut self,
        mesh: MeshId,
        commands: &[DrawIndexedIndirectCommand],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<DrawIndexedIndirectCommand>> {
        self.require_indirect(false)?;
        let capacity = self
            .meshes
            .get(mesh)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .index_count();
        self.allocate_indirect(mesh, capacity as u32, commands, usage)
    }
    pub(crate) fn create_dispatch_indirect_buffer(
        &mut self,
        commands: &[DispatchIndirectCommand],
        usage: BufferUsage,
    ) -> EngineResult<IndirectBuffer<DispatchIndirectCommand>> {
        self.require_indirect(true)?;
        self.allocate_indirect((), 0, commands, usage)
    }
    pub(crate) fn update_indirect_buffer<C: IndirectCommand>(
        &mut self,
        buffer: IndirectBuffer<C>,
        first: usize,
        commands: &[C],
    ) -> EngineResult<()> {
        let offset = buffer.offset(first, commands.len())?;
        self.command_handle(buffer)?;
        self.validate_commands(buffer.target, buffer.capacity, commands)?;
        self.resource_barriers(&[ResourceBarrier::new(
            ResourceState::StorageWrite,
            ResourceState::BufferCopyWrite,
        )])?;
        self.update_shader_storage_buffer(
            buffer.storage,
            offset as usize,
            IndirectBuffer::<C>::bytes(commands),
        )
    }
    fn command_handle<C: IndirectCommand>(
        &self,
        buffer: IndirectBuffer<C>,
    ) -> EngineResult<glow::NativeBuffer> {
        self.shader_storage_buffers
            .get(buffer.storage)
            .map(|s| s.handle())
            .ok_or(EngineError::InvalidGraphicsResource)
    }
    pub(crate) fn draw_indirect(
        &mut self,
        shader: ShaderId,
        buffer: IndirectBuffer<DrawIndirectCommand>,
        first: usize,
        count: usize,
    ) -> EngineResult<()> {
        self.submit_indirect(shader, buffer, buffer.target, false, first, count)
    }
    pub(crate) fn draw_indexed_indirect(
        &mut self,
        shader: ShaderId,
        buffer: IndirectBuffer<DrawIndexedIndirectCommand>,
        first: usize,
        count: usize,
    ) -> EngineResult<()> {
        let array = self
            .meshes
            .get(buffer.target)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .vertex_array();
        self.submit_indirect(shader, buffer, array, true, first, count)
    }
    fn submit_indirect<C: IndirectCommand>(
        &mut self,
        shader: ShaderId,
        buffer: IndirectBuffer<C>,
        array: VertexArrayId,
        indexed: bool,
        first: usize,
        count: usize,
    ) -> EngineResult<()> {
        self.require_indirect(false)?;
        if count > 1 && !self.indirect.capabilities.multi_draw {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "Multi-draw indirect",
            });
        }
        let offset = buffer.offset(first, count)?;
        let handle = self.command_handle(buffer)?;
        let vao = self
            .vertex_arrays
            .get(array)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .handle();
        self.validate_uniform_blocks(shader)?;
        self.bind_draw_pipeline(shader)?;
        self.resource_barriers(&[ResourceBarrier::new(
            ResourceState::StorageWrite,
            ResourceState::IndirectRead,
        )])?;
        let gl = &self.gl;
        let result = unsafe {
            let previous = gl.get_parameter_buffer(glow::DRAW_INDIRECT_BUFFER_BINDING);
            let previous_vao = gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING);
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::DRAW_INDIRECT_BUFFER, Some(handle));
            let result = self
                .check_gl_error()
                .and_then(|_| self.indirect.draw(gl, indexed, offset, count as i32));
            gl.bind_buffer(glow::DRAW_INDIRECT_BUFFER, previous);
            gl.bind_vertex_array(previous_vao);
            result.and(self.check_gl_error())
        };
        if result.is_ok() {
            self.profiler.record_indirect_draw(indexed, count as u64);
        }
        result
    }
    pub(crate) fn dispatch_compute_indirect(
        &mut self,
        shader: ComputeShaderId,
        buffer: IndirectBuffer<DispatchIndirectCommand>,
        index: usize,
    ) -> EngineResult<()> {
        self.require_indirect(true)?;
        let offset = buffer.offset(index, 1)?;
        let handle = self.command_handle(buffer)?;
        let program = self
            .compute_shaders
            .get(shader)
            .ok_or(EngineError::InvalidGraphicsResource)?
            .handle();
        self.resource_barriers(&[
            ResourceBarrier::new(ResourceState::StorageWrite, ResourceState::IndirectRead),
            ResourceBarrier::new(ResourceState::StorageWrite, ResourceState::BufferCopyRead),
        ])?;
        let mut bytes = [0; 12];
        self.read_shader_storage_buffer(buffer.storage, offset as usize, &mut bytes)?;
        let [x, y, z] = [0, 4, 8]
            .map(|i| u32::from_ne_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]));
        DispatchIndirectCommand { x, y, z }.validate(0, self.compute_limits)?;
        let gl = &self.gl;
        let previous = unsafe { gl.get_parameter_program(glow::CURRENT_PROGRAM) };
        let result = unsafe {
            let old = gl.get_parameter_buffer(glow::DISPATCH_INDIRECT_BUFFER_BINDING);
            gl.use_program(Some(program));
            gl.bind_buffer(glow::DISPATCH_INDIRECT_BUFFER, Some(handle));
            let result = self
                .check_gl_error()
                .map(|_| gl.dispatch_compute_indirect(offset));
            gl.bind_buffer(glow::DISPATCH_INDIRECT_BUFFER, old);
            gl.use_program(previous);
            result.and(self.check_gl_error())
        };
        if result.is_ok() {
            if previous != Some(program) {
                self.profiler.record_shader_change();
                self.profiler.record_shader_change();
            }
            self.profiler.record_compute_dispatch(x, y, z);
        }
        result
    }
}
