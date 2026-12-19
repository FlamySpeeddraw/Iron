use glow::HasContext;

use crate::{EngineError, EngineResult};

use crate::graphics::resources::ResourceId;

use super::InstanceData;

pub enum InstanceBufferResource {}

pub type InstanceBufferId = ResourceId<InstanceBufferResource>;

pub(crate) struct InstanceBuffer {
    handle: glow::NativeBuffer,
    capacity: usize,
    count: usize,
    staging: Vec<f32>,
}

impl InstanceBuffer {
    pub(crate) fn new(gl: &glow::Context, capacity: usize) -> EngineResult<Self> {
        let size = capacity
            .checked_mul(InstanceData::SIZE)
            .filter(|&size| size > 0 && size <= i32::MAX as usize)
            .ok_or(EngineError::InvalidInstanceCapacity)?;

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::InstanceBufferCreation(format!(
                    "OpenGL error: 0x{error:04X}"
                )));
            }

            let handle = gl
                .create_buffer()
                .map_err(EngineError::InstanceBufferCreation)?;

            let previous = gl.get_parameter_buffer(glow::ARRAY_BUFFER_BINDING);

            gl.bind_buffer(glow::ARRAY_BUFFER, Some(handle));

            gl.buffer_data_size(glow::ARRAY_BUFFER, size as i32, glow::DYNAMIC_DRAW);

            gl.bind_buffer(glow::ARRAY_BUFFER, previous);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                gl.delete_buffer(handle);

                return Err(EngineError::InstanceBufferCreation(format!(
                    "OpenGL error: 0x{error:04X}"
                )));
            }

            Ok(Self {
                handle,
                capacity,
                count: 0,
                staging: Vec::new(),
            })
        }
    }

    pub(crate) fn update(
        &mut self,
        gl: &glow::Context,
        instances: &[InstanceData],
    ) -> EngineResult<()> {
        if instances.len() > self.capacity {
            return Err(EngineError::InstanceCapacityExceeded {
                requested: instances.len(),
                capacity: self.capacity,
            });
        }

        if instances.iter().any(|data| !data.is_valid()) {
            return Err(EngineError::InvalidInstanceData);
        }

        if instances.is_empty() {
            self.count = 0;

            return Ok(());
        }

        self.staging.clear();

        self.staging
            .extend(instances.iter().flat_map(|instance| instance.to_array()));

        let bytes = unsafe {
            std::slice::from_raw_parts(
                self.staging.as_ptr().cast::<u8>(),
                self.staging.len() * size_of::<f32>(),
            )
        };

        unsafe {
            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::InstanceBufferCreation(format!(
                    "OpenGL error: 0x{error:04X}"
                )));
            }

            let previous = gl.get_parameter_buffer(glow::ARRAY_BUFFER_BINDING);

            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.handle));

            gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes);

            gl.bind_buffer(glow::ARRAY_BUFFER, previous);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                self.count = 0;

                return Err(EngineError::InstanceBufferCreation(format!(
                    "OpenGL error: 0x{error:04X}"
                )));
            }
        }

        self.count = instances.len();

        Ok(())
    }

    pub(crate) fn handle(&self) -> glow::NativeBuffer {
        self.handle
    }

    pub(crate) fn capacity(&self) -> usize {
        self.capacity
    }

    pub(crate) fn count(&self) -> usize {
        self.count
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_buffer(self.handle);
        }
    }
}
