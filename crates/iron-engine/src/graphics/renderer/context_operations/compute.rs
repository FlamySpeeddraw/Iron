use crate::{ComputeLimits, ComputeShaderId, EngineResult, WorkgroupCount};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn compute_limits(&self) -> ComputeLimits {
        self.renderer.compute_limits()
    }

    pub fn create_compute_shader(&mut self, source: &str) -> EngineResult<ComputeShaderId> {
        self.create_compute_shader_variant(source, &crate::ShaderVariant::default())
    }

    pub fn create_compute_shader_variant(
        &mut self,
        source: &str,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ComputeShaderId> {
        let source = variant.preprocess(source)?;
        self.ensure_current();
        self.renderer.create_compute_shader(&source)
    }

    pub fn create_compute_shader_variant_from_file(
        &mut self,
        path: impl AsRef<std::path::Path>,
        variant: &crate::ShaderVariant,
    ) -> EngineResult<ComputeShaderId> {
        let source = variant.preprocess_file(path)?;
        self.ensure_current();
        self.renderer.create_compute_shader(&source)
    }

    pub fn delete_compute_shader(&mut self, id: ComputeShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_compute_shader(id)
    }

    pub fn dispatch_compute(
        &mut self,
        id: ComputeShaderId,
        x: u32,
        y: u32,
        z: u32,
    ) -> EngineResult<()> {
        self.dispatch_compute_groups(id, WorkgroupCount::new(x, y, z))
    }

    pub fn dispatch_compute_groups(
        &mut self,
        id: ComputeShaderId,
        groups: WorkgroupCount,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.dispatch_compute(id, groups)
    }

    pub fn set_compute_uniform_float(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: f32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_compute_uniform_float(id, name, value)
    }

    pub fn set_compute_uniform_int(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: i32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_compute_uniform_int(id, name, value)
    }

    pub fn set_compute_uniform_uint(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: u32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_compute_uniform_uint(id, name, value)
    }

    pub fn set_compute_uniform_vec3(
        &mut self,
        id: ComputeShaderId,
        name: &str,
        value: [f32; 3],
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_compute_uniform_vec3(id, name, value)
    }

    pub fn compute_memory_barrier(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.compute_memory_barrier()
    }
}
