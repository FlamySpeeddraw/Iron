use crate::{BufferUsage, Camera, CameraUniformData, EngineResult, ShaderId, UniformBufferId};

use crate::graphics::camera::CameraUniformBuffer;

use super::super::Renderer;

impl Renderer {
    pub(crate) fn prepare_camera_uniform_buffer(
        &mut self,
        camera: &Camera,
    ) -> EngineResult<(UniformBufferId, bool)> {
        if self.camera_uniform_buffer.is_none() {
            let id = self.create_uniform_buffer(CameraUniformData::SIZE, BufferUsage::Dynamic)?;

            self.camera_uniform_buffer = Some(CameraUniformBuffer::new(id));
        }

        let buffer = self
            .camera_uniform_buffer
            .as_ref()
            .expect("Camera uniform buffer initialized");

        let id = buffer.id;
        let data = CameraUniformData::new(camera);
        let needs_update = buffer.needs_update(&data);

        self.bind_uniform_buffer(id, CameraUniformBuffer::BINDING)?;

        Ok((id, needs_update))
    }

    pub(crate) fn cache_camera_uniform_data(&mut self, data: CameraUniformData) {
        if let Some(buffer) = self.camera_uniform_buffer.as_mut() {
            buffer.set_data(data);
        }
    }

    pub(crate) fn shader_uses_camera_uniform_buffer(&self, shader: ShaderId) -> EngineResult<bool> {
        Ok(self
            .shader_uniform_blocks(shader)?
            .iter()
            .any(|block| block.name == CameraUniformBuffer::BLOCK_NAME))
    }

    pub(crate) fn bind_camera_uniform_block(&mut self, shader: ShaderId) -> EngineResult<()> {
        self.bind_uniform_block(
            shader,
            CameraUniformBuffer::BLOCK_NAME,
            CameraUniformBuffer::BINDING,
        )
    }
}
