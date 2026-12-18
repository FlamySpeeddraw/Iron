use crate::{Camera, CameraUniformData, EngineResult, ShaderId};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn update_camera_uniform_buffer(&mut self, camera: &Camera) -> EngineResult<()> {
        self.ensure_current();

        let (id, needs_update) = self.renderer.prepare_camera_uniform_buffer(camera)?;

        if needs_update {
            let data = CameraUniformData::new(camera);

            self.update_uniform_buffer_f32(id, 0, data.as_slice())?;

            self.renderer.cache_camera_uniform_data(data);
        }

        Ok(())
    }

    pub fn shader_uses_camera_uniform_buffer(&self, shader: ShaderId) -> EngineResult<bool> {
        self.renderer.shader_uses_camera_uniform_buffer(shader)
    }

    pub fn bind_camera_uniform_block(&mut self, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_camera_uniform_block(shader)
    }
}
