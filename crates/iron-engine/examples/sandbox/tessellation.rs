use super::*;
use engine::{Geometry, HeightMap, PatchRenderer, TessellationSettings};

pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
    let Some(limit) = gpu.max_tessellation_level() else {
        return Err(BackendError("Tessellation indisponible sur ce GPU".into()));
    };
    let mut values = Vec::with_capacity(129 * 129);
    for row in -64..=64 {
        for col in -64..=64 {
            let x = col as f32 / 64.;
            let z = row as f32 / 64.;
            let r = x * x + z * z;
            values.push(
                (1. - r).max(0.).powi(2)
                    * (1.4 + 0.38 * (22. * r + 2. * x).cos() + 0.18 * (14. * z).sin()),
            );
        }
    }
    let map = HeightMap::new(129, 129, 1., values)?;
    let patches = Geometry::plane(10., 10., 1, 1)?;
    let renderer = PatchRenderer::new(gpu, &patches, &map)?;
    let mut scene = Scene::default();
    let initial = || Controls {
        radius: 11.,
        elevation: 0.82,
        ..Default::default()
    };
    let mut controls = initial();
    let mut previous = Instant::now();
    let mut settings = TessellationSettings {
        edge_pixels: 12.,
        max_level: limit,
        displacement_scale: 1.,
    };
    if verify {
        assert!(
            renderer
                .update(
                    gpu,
                    &scene.camera,
                    TessellationSettings {
                        max_level: limit + 1,
                        ..settings
                    }
                )
                .is_err()
        );
    }
    let mut pixels = Vec::new();
    println!(
        "F11 | 2 patches | limite {limit} | T tessellation | D relief | souris orbite | molette zoom"
    );
    while verify || running(gpu) {
        if verify {
            let (level, pixels_per_edge, scale) = [
                (1, 12., 1.),
                (limit, 12., 1.),
                (limit, 10000., 1.),
                (limit, 12., 0.),
            ][pixels.len()];
            settings = TessellationSettings {
                edge_pixels: pixels_per_edge,
                max_level: level,
                displacement_scale: scale,
            };
        } else {
            let now = Instant::now();
            controls.update(gpu.input(), (now - previous).as_secs_f32().min(0.1));
            previous = now;
            if gpu.input().is_key_pressed(Key::R) {
                controls = initial();
            }
            if gpu.input().is_key_pressed(Key::T) {
                settings.max_level = if settings.max_level == 1 { limit } else { 1 };
            }
            if gpu.input().is_key_pressed(Key::D) {
                settings.displacement_scale = 1. - settings.displacement_scale;
            }
        }
        controls.camera(&mut scene);
        renderer.update(gpu, &scene.camera, settings)?;
        if verify {
            pixels.push(
                gpu.submit_sample()?
                    .ok_or_else(|| BackendError("Missing tessellation sample".into()))?,
            );
            if pixels.len() == 4 {
                println!("F11 tessellation {pixels:?}");
                assert_ne!(pixels[0], pixels[1]);
                assert_eq!(pixels[0], pixels[2]);
                assert!(
                    pixels[3]
                        .iter()
                        .zip(pixels[0])
                        .all(|(a, b)| a.abs_diff(b) <= 2)
                );
                break;
            }
        } else if !gpu.submit()? {
            break;
        }
    }
    gpu.release()?;
    if verify {
        assert!(renderer.update(gpu, &scene.camera, settings).is_err());
        let hits = gpu.pipeline_cache_hits();
        let cached = PatchRenderer::new(gpu, &patches, &map)?;
        assert!(gpu.pipeline_cache_hits() > hits);
        assert!(renderer.update(gpu, &scene.camera, settings).is_err());
        cached.update(gpu, &scene.camera, settings)?;
        assert_eq!(gpu.submit_sample()?, pixels.last().copied());
        gpu.release()?;
    }
    Ok(())
}
