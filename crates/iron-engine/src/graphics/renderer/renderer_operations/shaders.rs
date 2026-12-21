use std::path::Path;

use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::shaders::{Shader, ShaderId, UniformBlockInfo, UniformInfo},
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn create_shader(
        &mut self,
        vertex_source: &str,
        fragment_source: &str,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ShaderId> {
        let vertex = variant.preprocess(vertex_source)?;
        let fragment = variant.preprocess(fragment_source)?;
        let shader = Shader::new(&self.gl, &mut self.shader_cache, &vertex, &fragment)?;

        self.profiler.record_resource_creation();
        Ok(self.shaders.insert(shader))
    }

    pub(crate) fn create_shader_from_files(
        &mut self,
        vertex_path: &Path,
        fragment_path: &Path,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ShaderId> {
        let shader = Shader::from_files(
            &self.gl,
            &mut self.shader_cache,
            vertex_path,
            fragment_path,
            variant,
        )?;

        self.profiler.record_resource_creation();
        Ok(self.shaders.insert(shader))
    }

    pub(crate) fn shader_cache_statistics(&self) -> crate::ShaderCacheStatistics {
        self.shader_cache.statistics()
    }

    pub(crate) fn clear_shader_cache(&mut self) {
        self.shader_cache.clear(&self.gl);
    }

    pub(crate) fn bind_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        let shader = self
            .shaders
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if self.active_shader == Some(id) {
            return Ok(());
        }

        self.check_gl_error()?;

        self.pipelines.forget_binding();
        shader.bind(&self.gl);

        self.check_gl_error()?;

        self.profiler.record_shader_change();
        self.active_shader = Some(id);

        Ok(())
    }

    pub(crate) fn unbind_shader(&mut self) {
        if self.active_shader.is_none() {
            return;
        }

        unsafe {
            self.gl.use_program(None);
        }

        self.profiler.record_shader_change();
        self.pipelines.forget_binding();
        self.active_shader = None;
    }

    pub(in super::super) fn destroy_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        if self
            .materials
            .values()
            .any(|material| material.shader() == id)
        {
            return Err(EngineError::ResourceInUse);
        }

        let shader = self
            .shaders
            .remove(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        if self.active_shader == Some(id) {
            self.unbind_shader();
        }

        self.pipelines.invalidate_shader(id);
        shader.destroy(&self.gl);
        self.profiler.record_resource_destruction();

        Ok(())
    }

    pub(crate) fn delete_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        if self.assets.shaders.contains(id) {
            return Err(EngineError::AssetManagedResource);
        }

        self.destroy_shader(id)
    }

    pub(crate) fn shader_uniforms(&self, shader_id: ShaderId) -> EngineResult<Vec<UniformInfo>> {
        let shader = self
            .shaders
            .get(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(shader.uniforms().to_vec())
    }

    pub(crate) fn shader_uniform_info(
        &self,
        shader_id: ShaderId,
        name: &str,
    ) -> EngineResult<Option<UniformInfo>> {
        let shader = self
            .shaders
            .get(shader_id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(shader.uniform_info(name)?.cloned())
    }

    pub(crate) fn shader_uniform_blocks(&self, id: ShaderId) -> EngineResult<&[UniformBlockInfo]> {
        let shader = self
            .shaders
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(shader.uniform_blocks())
    }

    pub(crate) fn set_shader_hot_reload(
        &mut self,
        id: ShaderId,
        enabled: bool,
    ) -> EngineResult<()> {
        let shader = self
            .shaders
            .get_mut(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        shader.set_hot_reload(enabled)
    }

    pub(crate) fn reload_shader(&mut self, id: ShaderId, force: bool) -> EngineResult<bool> {
        let sources = {
            let shader = self
                .shaders
                .get_mut(id)
                .ok_or(EngineError::InvalidGraphicsResource)?;

            shader.reload_sources(force)?
        };

        let Some(sources) = sources else {
            return Ok(false);
        };

        self.check_gl_error()?;

        let mut replacement = Shader::new(
            &self.gl,
            &mut self.shader_cache,
            &sources.vertex,
            &sources.fragment,
        )?;
        let restore_result = {
            let previous = self
                .shaders
                .get(id)
                .expect("Shader disappeared during reload");

            replacement.restore_uniform_block_bindings(&self.gl, previous)
        };

        if let Err(error) = restore_result {
            replacement.destroy(&self.gl);

            return Err(error);
        }

        if self.active_shader == Some(id) {
            self.unbind_shader();
        }

        let shader = self
            .shaders
            .get_mut(id)
            .expect("Shader disappeared during reload");

        shader.replace_program(replacement, &self.gl);
        self.pipelines.invalidate_shader(id);
        self.profiler.record_resource_creation();
        self.profiler.record_resource_destruction();

        Ok(true)
    }

    pub(in super::super) fn poll_shader_hot_reload(&mut self) {
        let pending: Vec<ShaderId> = self
            .shaders
            .iter_mut()
            .filter_map(|(id, shader)| {
                if shader.should_check_reload() {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();

        for id in pending {
            match self.reload_shader(id, false) {
                Ok(true) => {
                    println!("[Shader] Reloaded {:?}", id);
                }

                Ok(false) => {}

                Err(error) => {
                    eprintln!("[Shader] Reload failed for {:?}: {}", id, error);
                }
            }
        }
    }
}
