use super::*;
use engine::{HeightMap, Terrain};

fn landscape() -> EngineResult<Terrain> {
    let mut samples = Vec::with_capacity(145 * 145);
    for row in -72..=72 {
        for col in -72..=72 {
            let x = col as f32;
            let z = row as f32;
            let river = x + 12. * (z * 0.072).sin();
            let ridge = (0.12 * x + 0.07 * z).sin() * 2.2
                + (z * 0.19).cos() * 1.4
                + (x * 0.44 + z * 0.35).cos() * 0.55;
            let hills = 12. * (-((x - 28.).powi(2) + (z - 23.).powi(2)) / 620.).exp()
                + 9. * (-((x + 35.).powi(2) + (z + 16.).powi(2)) / 540.).exp();
            samples.push((ridge + hills + 2.) * (1. - (-river * river / 110.).exp()));
        }
    }
    let map = HeightMap::new(145, 145, 1., samples)?;
    Terrain::new(&map, 16, &[28., 54., 90.], 0.08, |chunk| {
        let t = (chunk.origin().y / 10.).clamp(0., 1.);
        Material {
            albedo: [0.085 + 0.39 * t, 0.27 + 0.12 * t, 0.115 + 0.19 * t],
            metallic: 0.,
            roughness: 0.91,
            emission: 0.08,
        }
    })
}

pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
    let terrain = landscape()?;
    let mut scene = Scene {
        instances: terrain.instances().to_vec(),
        shadows: false,
        bloom: 0.02,
        ..Scene::default()
    };
    let meshes = terrain.meshes().iter().collect::<Vec<_>>();
    let mut renderer =
        SceneRenderer::from_meshes(gpu, &meshes, scene.instances.len(), DrawMode::Direct, None)?;
    terrain.configure_lod(&mut renderer)?;
    renderer.set_cpu_culling(true)?;
    let mut controls = Controls {
        radius: 65.,
        elevation: 0.48,
        ..Default::default()
    };
    let mut previous = Instant::now();
    let mut frame = 0;
    let mut culling = true;
    let mut reference = None;
    println!("F10 | orbite souris | molette zoom | C culling | H statistiques | R reset");
    while verify || running(gpu) {
        if verify {
            controls.radius = [20., 20., 60., 155.][frame];
            culling = frame != 1;
        } else {
            let now = Instant::now();
            controls.update(gpu.input(), (now - previous).as_secs_f32().min(0.1));
            previous = now;
            if gpu.input().is_key_pressed(Key::C) {
                culling = !culling;
            }
        }
        renderer.set_cpu_culling(culling)?;
        controls.camera(&mut scene);
        renderer.update(gpu, &scene)?;
        if verify || gpu.input().is_key_pressed(Key::H) {
            let mut levels = [0; 4];
            for i in 0..scene.instances.len() {
                let level = renderer
                    .instance_lod(i)
                    .ok_or_else(|| BackendError("Missing chunk LOD".into()))?;
                levels[level] += 1;
            }
            let culled = renderer.preparation_stats().cpu_culled;
            println!(
                "Terrain distance {} LOD {levels:?} hors champ {culled}",
                controls.radius
            );
            if verify {
                let pixel = gpu
                    .submit_sample()?
                    .ok_or_else(|| BackendError("Missing terrain sample".into()))?;
                println!("Terrain pixel {pixel:?}");
                assert!(pixel[1] > 20);
                match frame {
                    0 => {
                        assert!(culled > 0 && culled < scene.instances.len());
                        assert!(levels[0] > 0 && levels[3] > 0);
                        reference = Some(pixel);
                    }
                    1 => {
                        assert_eq!(culled, 0);
                        assert_eq!(reference, Some(pixel));
                    }
                    2 => assert!(levels[2] > 0),
                    _ => {
                        assert_eq!(levels[0], 0);
                        assert!(levels[3] > levels[2]);
                    }
                }
                frame += 1;
                if frame == 4 {
                    break;
                }
                continue;
            }
        }
        if !gpu.submit()? {
            break;
        }
    }
    gpu.release()
}
