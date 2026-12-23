use super::*;
use engine::{Geometry, LodChain, LodLevel, LodMetric};

fn measure(gpu: &mut VulkanBackend, scene: &Scene, mesh: &Mesh) -> EngineResult<([u8; 4], usize)> {
    let mut renderer = SceneRenderer::new(gpu, mesh, scene.instances.len(), DrawMode::GpuDriven)?;
    let bytes = gpu.statistics().buffer_bytes;
    let mut times = Vec::new();
    for frame in 0..28 {
        renderer.update(gpu, scene)?;
        if !gpu.submit()? {
            return Err(BackendError("Mesh benchmark interrupted".into()));
        }
        gpu.wait_for_submission()?;
        if frame >= 4
            && let Some(duration) = gpu
                .device()
                .performance_snapshot()
                .and_then(|s| s.frame.gpu_time)
        {
            times.push(duration);
        }
    }
    times.sort_unstable();
    renderer.update(gpu, scene)?;
    let pixel = gpu
        .submit_sample()?
        .ok_or_else(|| BackendError("Missing optimization sample".into()))?;
    println!(
        "F12 indexed={} storage={bytes} median={:?} pixel={pixel:?}",
        !mesh.indices().is_empty(),
        times.get(times.len() / 2)
    );
    gpu.release()?;
    Ok((pixel, bytes))
}

pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
    let source = Geometry::uv_sphere(1., 96, 48)?;
    let optimized = source.optimized();
    let compressed = optimized.compress()?;
    let mesh = Mesh::from_indexed_geometry(&compressed.decode()?)?;
    let (simple, error) = optimized.simplified(800, 0.05, false)?;
    let lod = Mesh::from_indexed_geometry(&simple)?;
    println!(
        "F12 {:?} -> {:?} | {} meshlets | {} bytes -> {} | LOD {} error {error}",
        source.statistics(),
        optimized.statistics(),
        optimized.meshlets().iter().count(),
        optimized.vertices().len() * 48 + optimized.indices().len() * 4,
        compressed.encoded_bytes(),
        simple.triangle_count()
    );
    let mut scene = Scene {
        shadows: false,
        bloom: 0.,
        ..Scene::default()
    };
    for z in -2..=2 {
        for x in -2..=2 {
            scene.instances.push(Instance {
                mesh: 0,
                position: [x as f32 * 2.35, 0., z as f32 * 2.35],
                scale: 1.,
                yaw: 0.,
                material: Material {
                    albedo: [0.085 + 0.03 * x as f32, 0.3 + 0.09 * z as f32, 0.74],
                    metallic: 0.34,
                    roughness: 0.28,
                    emission: 0.2,
                },
            });
        }
    }
    let initial = || Controls {
        radius: 14.,
        elevation: 0.75,
        ..Default::default()
    };
    let mut controls = initial();
    controls.camera(&mut scene);
    if verify {
        let (reference, original) = measure(gpu, &scene, &Mesh::from_geometry(&source)?)?;
        let (pixel, bytes) = measure(gpu, &scene, &mesh)?;
        assert_eq!(reference, pixel);
        assert!(bytes < original && pixel[2] > 20);
    }
    let capacity = scene.instances.len();
    let create = |gpu: &mut VulkanBackend, adaptive: bool| -> EngineResult<SceneRenderer> {
        if !adaptive {
            return SceneRenderer::new(gpu, &mesh, capacity, DrawMode::GpuDriven);
        }
        let mut renderer =
            SceneRenderer::from_meshes(gpu, &[&mesh, &lod], capacity, DrawMode::GpuDriven, None)?;
        renderer.set_lod(
            0,
            Some(LodChain::new(
                LodMetric::Distance,
                vec![LodLevel {
                    mesh: 1,
                    threshold: 14.,
                }],
                0.05,
            )?),
        )?;
        Ok(renderer)
    };
    let mut adaptive = true;
    let mut renderer = create(gpu, adaptive)?;
    let mut previous = Instant::now();
    println!(
        "F12 | I LOD ou dessin indexe natif | molette zoom | souris orbite | H statistiques | R reset"
    );
    while verify || running(gpu) {
        if !verify {
            let now = Instant::now();
            controls.update(gpu.input(), (now - previous).as_secs_f32().min(0.1));
            previous = now;
            if gpu.input().is_key_pressed(Key::I) {
                adaptive = !adaptive;
                renderer = create(gpu, adaptive)?;
                println!("F12 LOD {adaptive}");
            }
            if gpu.input().is_key_pressed(Key::R) {
                controls = initial();
            }
        }
        controls.camera(&mut scene);
        renderer.update(gpu, &scene)?;
        if verify || gpu.input().is_key_pressed(Key::H) {
            let reduced = (0..scene.instances.len())
                .filter(|&i| renderer.instance_lod(i) == Some(1))
                .count();
            println!("F12 LOD {reduced}/{}", scene.instances.len());
            if verify {
                assert!(reduced > 0 && reduced < scene.instances.len());
                assert!(gpu.submit_sample()?.unwrap()[2] > 20);
                break;
            }
        }
        if !gpu.submit()? {
            break;
        }
    }
    gpu.release()?;
    if verify {
        check_large_mesh(gpu)?;
    }
    Ok(())
}

fn check_large_mesh(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let surface = Geometry::plane(10., 10., 256, 256)?;
    let mesh = Mesh::from_indexed_geometry(&surface)?;
    assert!(mesh.vertex_count() > u16::MAX as usize);
    let cube = box_mesh([0.5; 3])?;
    let mut scene = Scene {
        bloom: 0.,
        ..Scene::default()
    };
    Controls {
        radius: 10.,
        elevation: 0.8,
        ..Default::default()
    }
    .camera(&mut scene);
    scene.instances.push(Instance {
        mesh: 0,
        position: [0.; 3],
        scale: 1.,
        yaw: 0.,
        material: Material {
            albedo: [0.24, 0.65, 0.15],
            roughness: 0.7,
            metallic: 0.,
            emission: 0.2,
        },
    });
    let mut pixels = Vec::new();
    for path in 0..3 {
        let mut renderer = match path {
            0 => SceneRenderer::new(gpu, &mesh, 1, DrawMode::GpuDriven)?,
            1 => SceneRenderer::from_meshes(gpu, &[&cube, &mesh], 1, DrawMode::GpuDriven, None)?,
            _ => SceneRenderer::deferred(gpu, &[&cube, &mesh], 1, DrawMode::GpuDriven, None)?,
        };
        scene.instances[0].mesh = usize::from(path != 0);
        renderer.update(gpu, &scene)?;
        pixels.push(
            gpu.submit_sample()?
                .ok_or_else(|| BackendError("Missing indexed sample".into()))?,
        );
        gpu.release()?;
    }
    println!("F12 u32 native, mixed, deferred {pixels:?}");
    assert_eq!(pixels[0], pixels[1]);
    assert!(pixels.iter().all(|p| p[1] > p[0] && p[1] > p[2]));
    Ok(())
}
