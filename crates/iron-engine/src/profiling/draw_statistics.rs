#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DrawStatistics {
    submitted_triangles: u64,
    shader_changes: u64,
    texture_changes: u64,
    render_state_changes: u64,
    indirect_commands: u64,
    indirect_draw_calls: u64,
    draw_calls: u64,
    indexed_draw_calls: u64,
    instanced_draw_calls: u64,
    submitted_vertices: u64,
    submitted_indices: u64,
    submitted_instances: u64,
    compute_dispatches: u64,
    compute_workgroups: u64,
}

impl DrawStatistics {
    pub const fn indirect_commands(&self) -> u64 {
        self.indirect_commands
    }
    pub const fn indirect_draw_calls(&self) -> u64 {
        self.indirect_draw_calls
    }
    pub fn record_indirect_draw(&mut self, indexed: bool, count: u64) {
        self.draw_calls = self.draw_calls.saturating_add(1);
        self.indirect_draw_calls = self.indirect_draw_calls.saturating_add(1);
        self.indirect_commands = self.indirect_commands.saturating_add(count);
        if indexed {
            self.indexed_draw_calls = self.indexed_draw_calls.saturating_add(1)
        }
    }
    pub fn record_line_draw(&mut self, lines: u64) {
        self.draw_calls = self.draw_calls.saturating_add(1);
        self.submitted_vertices = self
            .submitted_vertices
            .saturating_add(lines.saturating_mul(2));
        self.submitted_instances = self.submitted_instances.saturating_add(1);
    }
    pub fn record_draw(&mut self, vertex_count: u64) {
        self.record_submission(vertex_count, 1, false, false);
    }

    pub fn record_indexed_draw(&mut self, index_count: u64) {
        self.record_submission(index_count, 1, true, false);
    }

    pub fn record_instanced_draw(&mut self, vertex_count: u64, instance_count: u64) {
        self.record_submission(vertex_count, instance_count, false, true);
    }

    pub fn record_indexed_instanced_draw(&mut self, index_count: u64, instance_count: u64) {
        self.record_submission(index_count, instance_count, true, true);
    }

    fn record_submission(
        &mut self,
        element_count: u64,
        instance_count: u64,
        indexed: bool,
        instanced: bool,
    ) {
        self.draw_calls = self.draw_calls.saturating_add(1);

        self.submitted_triangles = self
            .submitted_triangles
            .saturating_add((element_count / 3).saturating_mul(instance_count));
        if indexed {
            self.indexed_draw_calls = self.indexed_draw_calls.saturating_add(1);

            self.submitted_indices = self
                .submitted_indices
                .saturating_add(element_count.saturating_mul(instance_count));
        } else {
            self.submitted_vertices = self
                .submitted_vertices
                .saturating_add(element_count.saturating_mul(instance_count));
        }

        if instanced {
            self.instanced_draw_calls = self.instanced_draw_calls.saturating_add(1);
        }

        self.submitted_instances = self.submitted_instances.saturating_add(instance_count);
    }

    pub fn record_compute_dispatch(&mut self, groups_x: u32, groups_y: u32, groups_z: u32) {
        self.compute_dispatches = self.compute_dispatches.saturating_add(1);

        let workgroups = u64::from(groups_x)
            .saturating_mul(u64::from(groups_y))
            .saturating_mul(u64::from(groups_z));

        self.compute_workgroups = self.compute_workgroups.saturating_add(workgroups);
    }

    pub const fn submitted_triangles(&self) -> u64 {
        self.submitted_triangles
    }

    pub const fn shader_changes(&self) -> u64 {
        self.shader_changes
    }
    pub fn record_shader_change(&mut self) {
        self.shader_changes = self.shader_changes.saturating_add(1);
    }

    pub const fn texture_changes(&self) -> u64 {
        self.texture_changes
    }
    pub fn record_texture_change(&mut self) {
        self.texture_changes = self.texture_changes.saturating_add(1);
    }

    pub const fn render_state_changes(&self) -> u64 {
        self.render_state_changes
    }
    pub fn record_render_state_change(&mut self) {
        self.render_state_changes = self.render_state_changes.saturating_add(1);
    }

    pub const fn draw_calls(&self) -> u64 {
        self.draw_calls
    }

    pub const fn indexed_draw_calls(&self) -> u64 {
        self.indexed_draw_calls
    }

    pub const fn instanced_draw_calls(&self) -> u64 {
        self.instanced_draw_calls
    }

    pub const fn submitted_vertices(&self) -> u64 {
        self.submitted_vertices
    }

    pub const fn submitted_indices(&self) -> u64 {
        self.submitted_indices
    }

    pub const fn submitted_instances(&self) -> u64 {
        self.submitted_instances
    }

    pub const fn compute_dispatches(&self) -> u64 {
        self.compute_dispatches
    }

    pub const fn compute_workgroups(&self) -> u64 {
        self.compute_workgroups
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_complete_triangles_per_instance() {
        let mut stats = DrawStatistics::default();
        stats.record_draw(5);
        stats.record_indexed_instanced_draw(8, 3);
        assert_eq!(stats.submitted_triangles(), 7);
        stats.record_instanced_draw(u64::MAX, u64::MAX);
        assert_eq!(stats.submitted_triangles(), u64::MAX);
    }

    #[test]
    fn indirect_counts_do_not_invent_geometry() {
        let mut stats = DrawStatistics::default();
        stats.record_indirect_draw(true, 5);
        assert_eq!(stats.draw_calls(), 1);
        assert_eq!(stats.indirect_draw_calls(), 1);
        assert_eq!(stats.indirect_commands(), 5);
        assert_eq!(stats.indexed_draw_calls(), 1);
        assert_eq!(stats.submitted_triangles(), 0);
    }
    #[test]
    fn records_draw_calls() {
        let mut statistics = DrawStatistics::default();

        statistics.record_draw(3);
        statistics.record_indexed_draw(6);

        assert_eq!(statistics.draw_calls(), 2);
        assert_eq!(statistics.indexed_draw_calls(), 1);
        assert_eq!(statistics.submitted_vertices(), 3);
        assert_eq!(statistics.submitted_indices(), 6);
    }

    #[test]
    fn records_instanced_draws() {
        let mut statistics = DrawStatistics::default();

        statistics.record_indexed_instanced_draw(36, 100);

        assert_eq!(statistics.draw_calls(), 1);
        assert_eq!(statistics.indexed_draw_calls(), 1);
        assert_eq!(statistics.instanced_draw_calls(), 1);
        assert_eq!(statistics.submitted_indices(), 3600);
        assert_eq!(statistics.submitted_instances(), 100);
    }

    #[test]
    fn records_compute_dispatches() {
        let mut statistics = DrawStatistics::default();

        statistics.record_compute_dispatch(8, 8, 2);

        assert_eq!(statistics.compute_dispatches(), 1);
        assert_eq!(statistics.compute_workgroups(), 128);
    }

    #[test]
    fn resets_statistics() {
        let mut statistics = DrawStatistics::default();

        statistics.record_draw(3);
        statistics.reset();

        assert_eq!(statistics, DrawStatistics::default());
    }
}
