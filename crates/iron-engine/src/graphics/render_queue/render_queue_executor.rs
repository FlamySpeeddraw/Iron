use std::collections::HashSet;

use crate::{EngineError, EngineResult, MaterialId, RenderContext, ShaderId};

use super::{AutomaticInstancing, RenderBatcher, RenderCommand, RenderQueue, RenderQueueStats};

#[derive(Debug, Default)]
pub struct RenderQueueExecutor {
    batcher: RenderBatcher,
    instancing: AutomaticInstancing,
    instancing_shaders: HashSet<ShaderId>,
    stats: RenderQueueStats,
}

impl RenderQueueExecutor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stats(&self) -> RenderQueueStats {
        self.stats
    }

    pub fn batcher(&self) -> &RenderBatcher {
        &self.batcher
    }

    pub fn instancing(&self) -> &AutomaticInstancing {
        &self.instancing
    }

    pub fn instancing_mut(&mut self) -> &mut AutomaticInstancing {
        &mut self.instancing
    }

    pub fn instancing_enabled(&self) -> bool {
        self.instancing.is_enabled()
    }

    pub fn set_instancing_enabled(&mut self, enabled: bool) {
        self.instancing.set_enabled(enabled);
    }

    pub fn toggle_instancing(&mut self) {
        self.instancing.toggle();
    }

    pub fn register_instancing_shader(&mut self, shader: ShaderId) -> bool {
        self.instancing_shaders.insert(shader)
    }

    pub fn unregister_instancing_shader(&mut self, shader: ShaderId) -> bool {
        self.instancing_shaders.remove(&shader)
    }

    pub fn supports_instancing(&self, shader: ShaderId) -> bool {
        self.instancing_shaders.contains(&shader)
    }

    pub fn instancing_shader_count(&self) -> usize {
        self.instancing_shaders.len()
    }

    pub fn clear_instancing_shaders(&mut self) {
        self.instancing_shaders.clear();
    }

    pub(super) fn validate_command(
        ctx: &RenderContext<'_>,
        command: &RenderCommand,
    ) -> EngineResult<()> {
        if !command.is_valid()
            || ctx.material_shader(command.material)? != command.shader
            || ctx.material_render_state(command.material)? != command.render_state
        {
            return Err(EngineError::InvalidGraphicsResource);
        }

        Ok(())
    }

    fn transforms_support_instancing(commands: &[RenderCommand]) -> bool {
        commands.iter().all(|command| {
            let matrix = command.model_matrix.to_matrix3();
            let determinant = matrix.determinant();

            determinant.is_finite() && determinant > 0.0 && matrix.try_inverse().is_some()
        })
    }

    fn draw_classic(ctx: &mut RenderContext<'_>, command: &RenderCommand) -> EngineResult<()> {
        let normal_matrix = command
            .model_matrix
            .to_matrix3()
            .try_inverse()
            .ok_or(EngineError::InvalidNormalMatrix)?
            .transpose();

        ctx.set_uniform_mat4(command.shader, "uModel", command.model_matrix.to_array())?;

        ctx.set_uniform_mat3(command.shader, "uNormalMatrix", normal_matrix.to_array())?;

        ctx.draw_mesh(command.mesh, command.shader)
    }

    fn draw_instanced(
        ctx: &mut RenderContext<'_>,
        command: &RenderCommand,
        buffer: crate::InstanceBufferId,
    ) -> EngineResult<()> {
        ctx.set_uniform_bool(command.shader, "uInstanced", true)?;

        let result = ctx.draw_mesh_instanced(command.mesh, command.shader, buffer);

        let restore = ctx.set_uniform_bool(command.shader, "uInstanced", false);

        result.and(restore)
    }

    pub fn execute(
        &mut self,
        ctx: &mut RenderContext<'_>,
        queue: &mut RenderQueue,
    ) -> EngineResult<RenderQueueStats> {
        self.execute_with(ctx, queue, |_, _| Ok(()))
    }

    pub fn execute_with<F>(
        &mut self,
        ctx: &mut RenderContext<'_>,
        queue: &mut RenderQueue,
        mut configure_shader: F,
    ) -> EngineResult<RenderQueueStats>
    where
        F: FnMut(&mut RenderContext<'_>, ShaderId) -> EngineResult<()>,
    {
        self.stats.reset();

        self.stats.submitted_commands = queue.len();

        queue.sort();

        self.batcher.build(queue);

        self.stats.batches = self.batcher.len();

        let mut active_shader: Option<ShaderId> = None;
        let mut active_material: Option<MaterialId> = None;

        for batch in self.batcher.batches() {
            let commands = batch
                .commands(queue)
                .ok_or(EngineError::InvalidGraphicsResource)?;

            let first = commands
                .first()
                .ok_or(EngineError::InvalidGraphicsResource)?;

            Self::validate_command(ctx, first)?;

            if active_shader != Some(first.shader) {
                configure_shader(ctx, first.shader)?;

                active_shader = Some(first.shader);
                active_material = None;

                self.stats.shader_groups += 1;
            }

            if active_material != Some(first.material) {
                ctx.apply_material(first.material)?;

                active_material = Some(first.material);

                self.stats.material_applications += 1;
            }

            let shader_supports_instancing = self.instancing_shaders.contains(&first.shader);

            let use_instancing = shader_supports_instancing
                && self.instancing.can_instance(commands)
                && ctx.mesh_supports_instancing(first.mesh)?
                && Self::transforms_support_instancing(commands);

            if use_instancing && let Some(buffer) = self.instancing.prepare(ctx, commands)? {
                Self::draw_instanced(ctx, first, buffer)?;

                self.stats.instanced_draw_calls += 1;
                self.stats.rendered_instances += commands.len();

                continue;
            }

            if shader_supports_instancing {
                ctx.set_uniform_bool(first.shader, "uInstanced", false)?;
            }

            for command in commands {
                Self::draw_classic(ctx, command)?;

                self.stats.classic_draw_calls += 1;
            }
        }

        Ok(self.stats)
    }

    pub fn clear(&mut self) {
        self.batcher.clear();
        self.instancing.clear();
        self.stats.reset();
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        self.instancing.destroy(ctx)?;

        self.clear();
        self.instancing_shaders.clear();

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_executor() {
        let executor = RenderQueueExecutor::new();

        assert!(executor.instancing_enabled());
        assert_eq!(executor.instancing_shader_count(), 0);
        assert_eq!(executor.stats(), RenderQueueStats::default());
    }

    #[test]
    fn disable_instancing() {
        let mut executor = RenderQueueExecutor::new();

        executor.set_instancing_enabled(false);

        assert!(!executor.instancing_enabled());
    }

    #[test]
    fn toggle_instancing() {
        let mut executor = RenderQueueExecutor::new();

        executor.toggle_instancing();

        assert!(!executor.instancing_enabled());

        executor.toggle_instancing();

        assert!(executor.instancing_enabled());
    }
}
