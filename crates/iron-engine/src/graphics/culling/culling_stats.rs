#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CullingStats {
    pub tested_models: usize,
    pub rendered_models: usize,
    pub culled_models: usize,
    pub submitted_draw_calls: usize,
    pub saved_draw_calls: usize,
}

impl CullingStats {
    pub const fn new() -> Self {
        Self {
            tested_models: 0,
            rendered_models: 0,
            culled_models: 0,
            submitted_draw_calls: 0,
            saved_draw_calls: 0,
        }
    }

    pub fn record_rendered(&mut self, mesh_count: usize) {
        self.tested_models += 1;
        self.rendered_models += 1;
        self.submitted_draw_calls += mesh_count;
    }

    pub fn record_culled(&mut self, mesh_count: usize) {
        self.tested_models += 1;
        self.culled_models += 1;
        self.saved_draw_calls += mesh_count;
    }

    pub fn culling_ratio(self) -> f32 {
        if self.tested_models == 0 {
            return 0.0;
        }

        self.culled_models as f32 / self.tested_models as f32
    }

    pub fn culling_percentage(self) -> f32 {
        self.culling_ratio() * 100.0
    }

    pub fn total_draw_calls(self) -> usize {
        self.submitted_draw_calls + self.saved_draw_calls
    }

    pub fn draw_call_reduction(self) -> f32 {
        let total = self.total_draw_calls();

        if total == 0 {
            return 0.0;
        }

        self.saved_draw_calls as f32 / total as f32
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statistics() {
        let mut stats = CullingStats::new();

        stats.record_rendered(2);
        stats.record_culled(3);
        stats.record_culled(5);

        assert_eq!(stats.tested_models, 3);
        assert_eq!(stats.rendered_models, 1);
        assert_eq!(stats.culled_models, 2);
        assert_eq!(stats.submitted_draw_calls, 2);
        assert_eq!(stats.saved_draw_calls, 8);
        assert_eq!(stats.total_draw_calls(), 10);
        assert_eq!(stats.draw_call_reduction(), 0.8);
    }

    #[test]
    fn empty_statistics() {
        let stats = CullingStats::new();

        assert_eq!(stats.culling_ratio(), 0.0);
        assert_eq!(stats.draw_call_reduction(), 0.0);
    }

    #[test]
    fn reset() {
        let mut stats = CullingStats::new();

        stats.record_rendered(5);
        stats.reset();

        assert_eq!(stats, CullingStats::default());
    }
}
