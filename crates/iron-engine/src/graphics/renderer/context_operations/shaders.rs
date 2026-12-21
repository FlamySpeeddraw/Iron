use std::path::Path;

use crate::{
    error::EngineResult,
    graphics::shaders::{ShaderId, UniformBlockInfo, UniformInfo},
};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn create_shader(
        &mut self,
        vertex_source: &str,
        fragment_source: &str,
    ) -> EngineResult<ShaderId> {
        self.create_shader_variant(
            vertex_source,
            fragment_source,
            &crate::ShaderVariant::default(),
        )
    }

    pub fn create_shader_variant(
        &mut self,
        vertex_source: &str,
        fragment_source: &str,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ShaderId> {
        self.ensure_current();
        self.renderer
            .create_shader(vertex_source, fragment_source, variant)
    }

    pub fn create_shader_from_files(
        &mut self,
        vertex_path: impl AsRef<Path>,
        fragment_path: impl AsRef<Path>,
    ) -> EngineResult<ShaderId> {
        self.create_shader_variant_from_files(
            vertex_path,
            fragment_path,
            &crate::ShaderVariant::default(),
        )
    }

    pub fn create_shader_variant_from_files(
        &mut self,
        vertex_path: impl AsRef<Path>,
        fragment_path: impl AsRef<Path>,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ShaderId> {
        let vertex_path = vertex_path.as_ref();
        let fragment_path = fragment_path.as_ref();

        self.ensure_current();
        self.renderer
            .create_shader_from_files(vertex_path, fragment_path, variant)
    }

    pub fn shader_cache_statistics(&self) -> crate::ShaderCacheStatistics {
        self.renderer.shader_cache_statistics()
    }

    pub fn clear_shader_cache(&mut self) {
        self.ensure_current();
        self.renderer.clear_shader_cache();
    }

    pub fn bind_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.bind_shader(id)
    }

    pub fn unbind_shader(&mut self) {
        self.ensure_current();
        self.renderer.unbind_shader();
    }

    pub fn delete_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.delete_shader(id)
    }

    pub fn shader_uniforms(&self, id: ShaderId) -> EngineResult<Vec<UniformInfo>> {
        self.renderer.shader_uniforms(id)
    }

    pub fn shader_uniform_info(
        &self,
        id: ShaderId,
        name: &str,
    ) -> EngineResult<Option<UniformInfo>> {
        self.renderer.shader_uniform_info(id, name)
    }

    pub fn shader_uniform_blocks(&self, id: ShaderId) -> EngineResult<&[UniformBlockInfo]> {
        self.renderer.shader_uniform_blocks(id)
    }

    pub fn set_shader_hot_reload(&mut self, id: ShaderId, enabled: bool) -> EngineResult<()> {
        self.renderer.set_shader_hot_reload(id, enabled)
    }

    pub fn reload_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.reload_shader(id, true)?;

        Ok(())
    }
}
