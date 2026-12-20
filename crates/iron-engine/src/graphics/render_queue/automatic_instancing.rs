use crate::{EngineError, EngineResult, InstanceBufferId, InstanceData, RenderContext};

use super::RenderCommand;

#[derive(Debug)]
pub struct AutomaticInstancing {
    enabled: bool,
    minimum_instances: usize,
    buffer: Option<InstanceBufferId>,
    instances: Vec<InstanceData>,
}

impl Default for AutomaticInstancing {
    fn default() -> Self {
        Self {
            enabled: true,
            minimum_instances: 2,
            buffer: None,
            instances: Vec::new(),
        }
    }
}

impl AutomaticInstancing {
    pub const DEFAULT_CAPACITY: usize = 256;

    pub const MAX_CAPACITY: usize = i32::MAX as usize / InstanceData::SIZE;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    pub fn minimum_instances(&self) -> usize {
        self.minimum_instances
    }

    pub fn set_minimum_instances(&mut self, count: usize) {
        self.minimum_instances = count.max(2);
    }

    pub fn buffer(&self) -> Option<InstanceBufferId> {
        self.buffer
    }

    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    pub fn instances(&self) -> &[InstanceData] {
        &self.instances
    }

    pub fn capacity(&self, ctx: &RenderContext<'_>) -> EngineResult<usize> {
        match self.buffer {
            Some(buffer) => ctx.instance_buffer_capacity(buffer),
            None => Ok(0),
        }
    }

    pub fn can_instance(&self, commands: &[RenderCommand]) -> bool {
        if !self.enabled
            || commands.len() < self.minimum_instances
            || commands.len() > Self::MAX_CAPACITY
        {
            return false;
        }

        let Some(first) = commands.first() else {
            return false;
        };

        first.phase.supports_batching()
            && commands
                .iter()
                .all(|command| command.is_valid() && first.is_batch_compatible(command))
    }

    pub fn reserve(&mut self, ctx: &mut RenderContext<'_>, required: usize) -> EngineResult<()> {
        if required > Self::MAX_CAPACITY {
            return Err(EngineError::InvalidInstanceCapacity);
        }

        if self.capacity(ctx)? >= required {
            return Ok(());
        }

        let capacity = required
            .max(Self::DEFAULT_CAPACITY)
            .next_power_of_two()
            .min(Self::MAX_CAPACITY);

        if let Some(buffer) = self.buffer {
            ctx.delete_instance_buffer(buffer)?;
            self.buffer = None;
        }

        self.buffer = Some(ctx.create_instance_buffer(capacity)?);

        Ok(())
    }

    pub fn prepare(
        &mut self,
        ctx: &mut RenderContext<'_>,
        commands: &[RenderCommand],
    ) -> EngineResult<Option<InstanceBufferId>> {
        self.instances.clear();

        if !self.can_instance(commands) {
            return Ok(None);
        }

        self.reserve(ctx, commands.len())?;

        self.instances.extend(
            commands
                .iter()
                .map(|command| InstanceData::new(command.model_matrix, [1.0; 4])),
        );

        let buffer = self.buffer.ok_or(EngineError::InvalidGraphicsResource)?;

        ctx.update_instance_buffer(buffer, &self.instances)?;

        Ok(Some(buffer))
    }

    pub fn clear(&mut self) {
        self.instances.clear();
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if let Some(buffer) = self.buffer {
            ctx.delete_instance_buffer(buffer)?;
            self.buffer = None;
        }

        self.instances.clear();

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_configuration() {
        let instancing = AutomaticInstancing::new();

        assert!(instancing.is_enabled());
        assert_eq!(instancing.minimum_instances(), 2);
        assert!(instancing.buffer().is_none());
        assert_eq!(instancing.instance_count(), 0);
    }

    #[test]
    fn toggle_instancing() {
        let mut instancing = AutomaticInstancing::new();

        instancing.toggle();

        assert!(!instancing.is_enabled());

        instancing.toggle();

        assert!(instancing.is_enabled());
    }

    #[test]
    fn minimum_instances_is_clamped() {
        let mut instancing = AutomaticInstancing::new();

        instancing.set_minimum_instances(0);

        assert_eq!(instancing.minimum_instances(), 2);

        instancing.set_minimum_instances(16);

        assert_eq!(instancing.minimum_instances(), 16);
    }

    #[test]
    fn empty_commands_are_rejected() {
        let instancing = AutomaticInstancing::new();

        assert!(!instancing.can_instance(&[]));
    }
}
