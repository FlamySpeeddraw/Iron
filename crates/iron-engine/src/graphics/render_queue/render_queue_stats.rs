#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RenderQueueStats {
    pub submitted_commands: usize,
    pub batches: usize,
    pub classic_draw_calls: usize,
    pub instanced_draw_calls: usize,
    pub rendered_instances: usize,
    pub material_applications: usize,
    pub shader_groups: usize,
}

impl RenderQueueStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn draw_calls(&self) -> usize {
        self.classic_draw_calls + self.instanced_draw_calls
    }

    pub const fn rendered_commands(&self) -> usize {
        self.classic_draw_calls + self.rendered_instances
    }

    pub const fn saved_draw_calls(&self) -> usize {
        self.rendered_commands().saturating_sub(self.draw_calls())
    }

    pub fn draw_call_reduction(&self) -> f32 {
        let rendered = self.rendered_commands();

        if rendered == 0 {
            return 0.0;
        }

        self.saved_draw_calls() as f32 / rendered as f32
    }

    pub fn draw_call_reduction_percentage(&self) -> f32 {
        self.draw_call_reduction() * 100.0
    }

    pub fn average_instances_per_draw(&self) -> f32 {
        if self.instanced_draw_calls == 0 {
            return 0.0;
        }

        self.rendered_instances as f32 / self.instanced_draw_calls as f32
    }

    pub fn instancing_ratio(&self) -> f32 {
        let rendered = self.rendered_commands();

        if rendered == 0 {
            return 0.0;
        }

        self.rendered_instances as f32 / rendered as f32
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_statistics() {
        let stats = RenderQueueStats::new();

        assert_eq!(stats.draw_calls(), 0);
        assert_eq!(stats.saved_draw_calls(), 0);
        assert_eq!(stats.draw_call_reduction(), 0.0);
    }

    #[test]
    fn classic_rendering() {
        let stats = RenderQueueStats {
            submitted_commands: 100,
            classic_draw_calls: 100,
            ..Default::default()
        };

        assert_eq!(stats.draw_calls(), 100);
        assert_eq!(stats.rendered_commands(), 100);
        assert_eq!(stats.saved_draw_calls(), 0);
    }

    #[test]
    fn instanced_rendering() {
        let stats = RenderQueueStats {
            submitted_commands: 1000,
            instanced_draw_calls: 1,
            rendered_instances: 1000,
            ..Default::default()
        };

        assert_eq!(stats.draw_calls(), 1);
        assert_eq!(stats.rendered_commands(), 1000);
        assert_eq!(stats.saved_draw_calls(), 999);
        assert_eq!(stats.average_instances_per_draw(), 1000.0);
    }

    #[test]
    fn mixed_rendering() {
        let stats = RenderQueueStats {
            submitted_commands: 110,
            classic_draw_calls: 10,
            instanced_draw_calls: 2,
            rendered_instances: 100,
            ..Default::default()
        };

        assert_eq!(stats.draw_calls(), 12);
        assert_eq!(stats.rendered_commands(), 110);
        assert_eq!(stats.saved_draw_calls(), 98);
        assert_eq!(stats.average_instances_per_draw(), 50.0);
    }

    #[test]
    fn reset_statistics() {
        let mut stats = RenderQueueStats {
            submitted_commands: 100,
            classic_draw_calls: 100,
            ..Default::default()
        };

        stats.reset();

        assert_eq!(stats, RenderQueueStats::default());
    }
}
