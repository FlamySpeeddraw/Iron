use super::{
    Result, SAMPLES, SIZE, WARMUP,
    report::{Metrics, Timing},
};
use engine::{
    Camera, DrawMode, Geometry, GraphicsQuality, Instance, Material, Mesh, Scene, SceneRenderer,
    Vector3,
    backend::{GraphicsBackend, GraphicsResourceBackend, RendererBackend, VulkanBackend},
};
use std::time::Instant;

fn grid(side: usize) -> Result<Scene> {
    let mut camera = Camera::perspective(55_f32.to_radians(), 16. / 9., 0.1, 500.)
        .ok_or("Invalid projection")?;
    camera.set_position(Vector3::new(0., 0., -(side as f32) * 1.1));
    camera.look_at(Vector3::ZERO, Vector3::Y);
    let offset = (side - 1) as f32 * 0.5;
    let instances = (0..side * side)
        .map(|i| Instance {
            mesh: 0,
            position: [(i % side) as f32 - offset, (i / side) as f32 - offset, 0.],
            scale: 0.4,
            yaw: 0.25,
            material: Material {
                albedo: [0.02, 0.35, 0.88],
                metallic: 0.22,
                roughness: 0.36,
                emission: 0.08,
            },
        })
        .collect();
    Ok(Scene {
        camera,
        instances,
        shadows: false,
        ..Scene::default()
    })
}

pub fn measure(gpu: &mut VulkanBackend, quality: GraphicsQuality, side: usize) -> Result<Metrics> {
    let scene = grid(side)?;
    let mesh = Mesh::from_geometry(&Geometry::cuboid(Vector3::new(1., 1., 1.))?)?;
    let (mut renderer, selection) = SceneRenderer::with_quality(
        gpu,
        &[&mesh],
        scene.instances.len(),
        DrawMode::Direct,
        None,
        quality,
    )?;
    if selection.selected != quality {
        return Err("Requested quality unavailable".into());
    }
    let mut cpu = Vec::with_capacity(SAMPLES);
    let mut timestamps = Vec::with_capacity(SAMPLES);
    let mut metrics = Metrics {
        name: format!("{quality:?}-{side}x{side}"),
        ..Default::default()
    };
    for frame in 0..WARMUP + SAMPLES {
        if !gpu.poll_events() || gpu.extent() != SIZE {
            return Err("Benchmark window changed".into());
        }
        let start = Instant::now();
        renderer.update(gpu, &scene)?;
        let elapsed = start.elapsed();
        if !gpu.submit()? {
            return Err("Interrupted submission".into());
        }
        gpu.wait_for_submission()?;
        if frame < WARMUP {
            continue;
        }
        let snapshot = gpu
            .device()
            .performance_snapshot()
            .ok_or("Missing performance snapshot")?;
        if snapshot.frame.frame_index != gpu.statistics().submissions || gpu.extent() != SIZE {
            return Err("Invalid frame".into());
        }
        let triangles = snapshot.drawing.submitted_triangles();
        if triangles == 0 || (metrics.triangles != 0 && metrics.triangles != triangles) {
            return Err("Unstable draw workload".into());
        }
        metrics.triangles = triangles;
        cpu.push(elapsed.as_nanos().try_into()?);
        timestamps.push(
            snapshot
                .frame
                .gpu_time
                .ok_or("Missing GPU timestamps")?
                .as_nanos()
                .try_into()?,
        );
        let memory = snapshot.resources.memory;
        metrics.estimated_gpu_bytes = metrics.estimated_gpu_bytes.max(memory.estimated_gpu_bytes);
        metrics.live = metrics.live.max(memory.live_resources);
        metrics.unmeasured = metrics.unmeasured.max(memory.unmeasured_resources);
    }
    gpu.release()?;
    metrics.cpu_update_ns = Timing::from_samples(&mut cpu);
    metrics.gpu_ns = Timing::from_samples(&mut timestamps);
    Ok(metrics)
}
