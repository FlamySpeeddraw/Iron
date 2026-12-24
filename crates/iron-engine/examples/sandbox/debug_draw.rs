use super::*;
use engine::{Aabb, DebugDraw, Frustum, Matrix4, SpatialIndex};

#[derive(Default)]
pub(super) struct Overlay {
    draw: DebugDraw,
    frozen: Option<Frustum>,
}

impl Overlay {
    pub fn reset(&mut self) {
        self.frozen = None
    }
    pub fn draw(
        &mut self,
        gpu: &mut VulkanBackend,
        scene: &Scene,
        index: Option<&SpatialIndex>,
    ) -> EngineResult<()> {
        let [w, h] = gpu.extent();
        if w == 0 || h == 0 {
            return Ok(());
        }
        let mut camera = scene.camera.clone();
        camera.resize(w, h);
        let vp = camera.view_projection_matrix();
        if self.frozen.is_none() {
            self.frozen = Frustum::from_view_projection(vp);
        }
        let draw = &mut self.draw;
        draw.clear();
        let frustum = self
            .frozen
            .as_ref()
            .ok_or_else(|| BackendError("Invalid camera frustum".into()))?;
        draw.frustum(frustum, Vector3::new(1., 0.4, 0.95))?;
        if let Some(index) = index {
            index.draw_nodes(draw, 2, Vector3::new(0.1, 0.85, 1.));
            for (_, sphere) in index.bounding_spheres().skip(1).step_by(503) {
                draw.sphere(sphere, Vector3::new(1., 0.85, 0.05));
            }
        }
        let center = Vector3::from_array(scene.instances[0].position);
        let wall = Aabb::from_center_extents(center, Vector3::new(32., 13., 0.5))
            .ok_or_else(|| BackendError("Invalid wall bounds".into()))?;
        draw.aabb(wall, Vector3::new(1., 0.5, 0.1));
        draw.axes(Matrix4::IDENTITY, 16.);
        gpu.set_debug_draw(draw, vp)
    }
}

pub(super) fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    println!(
        "Debug drawing, Vulkan validation enabled = {}",
        gpu.validation_enabled()
    );
    let reference = gpu.submit_sample()?.unwrap();
    let baseline = gpu.device().performance_snapshot().unwrap().drawing;
    let mut draw = DebugDraw::default();
    let color = Vector3::new(1., 0., 1.);
    let h = gpu.extent()[1] as f32;
    for y in [-1. / h, 1. / h] {
        draw.line(Vector3::new(-0.9, y, 0.), Vector3::new(0.9, y, 0.), color);
    }
    let before = gpu.statistics().draws;
    let memory = gpu.device().resource_statistics();
    gpu.set_resource_budget(Some(engine::ResourceBudget::new(
        memory.estimated_gpu_bytes,
    )));
    let denied = gpu.set_debug_draw(&draw, Matrix4::IDENTITY);
    gpu.set_resource_budget(None);
    assert!(denied.is_err());
    assert_eq!(gpu.device().resource_statistics(), memory);
    gpu.set_debug_draw(&draw, Matrix4::IDENTITY)?;
    assert_eq!(gpu.submit_sample()?.unwrap(), [255, 0, 255, 255]);
    let overlay = gpu.device().performance_snapshot().unwrap().drawing;
    assert_eq!(
        overlay.submitted_triangles(),
        baseline.submitted_triangles()
    );
    assert_eq!(
        overlay.submitted_vertices(),
        baseline.submitted_vertices() + 4
    );
    if let Some(stats) = gpu.device().gpu_profiler_statistics() {
        assert!(stats.statistics("debug").is_some());
    }
    let with_lines = gpu.statistics().draws - before;
    let before = gpu.statistics().draws;
    assert_eq!(gpu.submit_sample()?.unwrap(), reference);
    assert_eq!(gpu.statistics().draws - before + 1, with_lines);
    draw.line(Vector3::ZERO, Vector3::splat(f32::NAN), color);
    assert!(gpu.set_debug_draw(&draw, Matrix4::IDENTITY).is_err());
    Ok(())
}
