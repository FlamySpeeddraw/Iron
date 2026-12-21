use glow::HasContext;

use crate::{EngineError, EngineResult, InstanceBufferId, InstanceData, MeshId, ShaderId};

use crate::graphics::instancing::InstanceBuffer;

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_instance_buffer(
        &mut self,
        capacity: usize,
    ) -> EngineResult<InstanceBufferId> {
        self.check_budget(
            capacity
                .checked_mul(InstanceData::SIZE)
                .ok_or(EngineError::InvalidInstanceCapacity)? as u64,
        )?;
        let buffer = InstanceBuffer::new(&self.gl, capacity)?;

        self.profiler.record_resource_creation();
        Ok(self.instance_buffers.insert(buffer))
    }

    pub(crate) fn update_instance_buffer(
        &mut self,
        id: InstanceBufferId,
        instances: &[InstanceData],
    ) -> EngineResult<()> {
        let buffer = self
            .instance_buffers
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let transfer = self.profiler.transfer_start();
        buffer.update(&self.gl, instances)?;
        self.profiler.record_transfer(transfer);
        self.profiler
            .record_buffer_upload((instances.len() * crate::InstanceData::SIZE) as u64);
        Ok(())
    }

    pub(crate) fn instance_buffer_capacity(&self, id: InstanceBufferId) -> EngineResult<usize> {
        let buffer = self
            .instance_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(buffer.capacity())
    }

    pub(crate) fn instance_buffer_count(&self, id: InstanceBufferId) -> EngineResult<usize> {
        let buffer = self
            .instance_buffers
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(buffer.count())
    }

    pub(crate) fn delete_instance_buffer(&mut self, id: InstanceBufferId) -> EngineResult<()> {
        self.check_gl_error()?;

        let buffer = self
            .instance_buffers
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        self.check_gl_error()
    }

    pub(crate) fn mesh_supports_instancing(&self, id: MeshId) -> EngineResult<bool> {
        let mesh = self
            .meshes
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let array = self
            .vertex_arrays
            .get(mesh.vertex_array())
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(
            (InstanceData::FIRST_ATTRIBUTE..=InstanceData::COLOR_ATTRIBUTE)
                .all(|location| !array.uses_attribute(location)),
        )
    }

    pub(crate) fn draw_mesh_instanced(
        &mut self,
        mesh: MeshId,
        shader: ShaderId,
        instances: InstanceBufferId,
    ) -> EngineResult<()> {
        let mesh = self
            .meshes
            .get(mesh)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let array_id = mesh.vertex_array();
        let index_count = mesh.index_count();

        let array = self
            .vertex_arrays
            .get(array_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let array_handle = array.handle();

        for location in InstanceData::FIRST_ATTRIBUTE..=InstanceData::COLOR_ATTRIBUTE {
            if array.uses_attribute(location) {
                return Err(EngineError::InstanceAttributeConflict(location));
            }
        }

        let buffer = self
            .instance_buffers
            .get(instances)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let instance_count = buffer.count() as i32;
        let buffer_handle = buffer.handle();

        self.validate_uniform_blocks(shader)?;

        if instance_count == 0 {
            return Ok(());
        }

        self.bind_draw_pipeline(shader)?;
        self.check_gl_error()?;

        let (previous_array, previous_buffer) = unsafe {
            (
                self.gl
                    .get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING),
                self.gl.get_parameter_buffer(glow::ARRAY_BUFFER_BINDING),
            )
        };

        unsafe {
            self.gl.bind_vertex_array(Some(array_handle));

            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer_handle));

            for column in 0..4 {
                let location = InstanceData::FIRST_ATTRIBUTE + column;

                self.gl.enable_vertex_attrib_array(location);

                self.gl.vertex_attrib_pointer_f32(
                    location,
                    4,
                    glow::FLOAT,
                    false,
                    InstanceData::STRIDE,
                    column as i32 * 16,
                );

                self.gl.vertex_attrib_divisor(location, 1);
            }

            self.gl
                .enable_vertex_attrib_array(InstanceData::COLOR_ATTRIBUTE);

            self.gl.vertex_attrib_pointer_f32(
                InstanceData::COLOR_ATTRIBUTE,
                4,
                glow::FLOAT,
                false,
                InstanceData::STRIDE,
                InstanceData::COLOR_OFFSET,
            );

            self.gl
                .vertex_attrib_divisor(InstanceData::COLOR_ATTRIBUTE, 1);
        }

        let result = self.check_gl_error().and_then(|_| {
            unsafe {
                self.gl.draw_elements_instanced(
                    glow::TRIANGLES,
                    index_count,
                    glow::UNSIGNED_INT,
                    0,
                    instance_count,
                );
            }

            self.check_gl_error()
        });

        unsafe {
            self.gl.bind_vertex_array(Some(array_handle));

            for location in InstanceData::FIRST_ATTRIBUTE..=InstanceData::COLOR_ATTRIBUTE {
                self.gl.disable_vertex_attrib_array(location);
                self.gl.vertex_attrib_divisor(location, 0);
            }

            self.gl.bind_vertex_array(previous_array);

            self.gl.bind_buffer(glow::ARRAY_BUFFER, previous_buffer);
        }

        let result = result.and(self.check_gl_error());

        if result.is_ok() {
            self.profiler.record_indexed_instanced_draw(
                index_count.max(0) as u64,
                instance_count.max(0) as u64,
            );
        }

        result
    }

    pub(crate) fn draw_mesh_instances(
        &mut self,
        mesh: MeshId,
        shader: ShaderId,
        count: u32,
    ) -> EngineResult<()> {
        let instance_count =
            i32::try_from(count).map_err(|_| EngineError::InvalidInstanceCapacity)?;

        let mesh = self
            .meshes
            .get(mesh)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let array_id = mesh.vertex_array();
        let index_count = mesh.index_count();

        let array = self
            .vertex_arrays
            .get(array_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let handle = array.handle();

        self.validate_uniform_blocks(shader)?;

        if instance_count == 0 {
            return Ok(());
        }

        self.bind_draw_pipeline(shader)?;
        self.check_gl_error()?;

        let previous = unsafe {
            self.gl
                .get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING)
        };

        unsafe {
            self.gl.bind_vertex_array(Some(handle));
        }

        let result = self.check_gl_error().and_then(|_| {
            unsafe {
                self.gl.draw_elements_instanced(
                    glow::TRIANGLES,
                    index_count,
                    glow::UNSIGNED_INT,
                    0,
                    instance_count,
                );
            }

            self.check_gl_error()
        });

        unsafe {
            self.gl.bind_vertex_array(previous);
        }

        let result = result.and(self.check_gl_error());

        if result.is_ok() {
            self.profiler.record_indexed_instanced_draw(
                index_count.max(0) as u64,
                instance_count.max(0) as u64,
            );
        }

        result
    }
}
