use super::*;
use engine::Geometry;

pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
    let sphere = Mesh::from_indexed_geometry(&Geometry::uv_sphere(2., 48, 24)?)?;
    let torus = Mesh::from_indexed_geometry(&Geometry::torus(1.7, 0.65, 48, 20)?)?;
    let wave = Mesh::from_indexed_geometry(&Geometry::parametric(48, 48, |uv| {
        let x = (uv.x - 0.5) * 5.;
        let z = (0.5 - uv.y) * 5.;
        Vector3::new(x, 0.42 * (2. * x).sin() * (2. * z).cos(), z)
    })?)?;
    let plane = Mesh::from_indexed_geometry(&Geometry::plane(5., 5., 8, 8)?)?;
    let meshes = [&sphere, &torus, &wave, &plane];
    let colors = [
        [0.06, 0.48, 0.92],
        [0.95, 0.29, 0.04],
        [0.04, 0.74, 0.38],
        [0.54, 0.23, 0.9],
    ];
    let mut scene = Scene {
        shadows: false,
        bloom: 0.03,
        ..Scene::default()
    };
    scene.instances.push(Instance {
        mesh: 0,
        position: [0.; 3],
        scale: 1.,
        yaw: 0.,
        material: Material {
            albedo: colors[0],
            metallic: 0.25,
            roughness: 0.32,
            emission: 0.18,
        },
    });
    let mut renderer = SceneRenderer::from_meshes(gpu, &meshes, 1, DrawMode::GpuDriven, None)?;
    let initial = || Controls {
        radius: 9.,
        azimuth: 0.38,
        elevation: 0.21,
        ..Controls::default()
    };
    let mut controls = initial();
    let mut previous = Instant::now();
    let mut selected = 0;
    println!(
        "F9 | 1 sphere | 2 tore | 3 surface ondulee | 4 plan | souris orbite | molette zoom | R reset"
    );
    while verify || running(gpu) {
        if !verify {
            let now = Instant::now();
            let input = gpu.input();
            controls.update(input, (now - previous).as_secs_f32().min(0.1));
            previous = now;
            if input.is_key_pressed(Key::R) {
                controls = initial();
                selected = 0;
            }
            if let Some(i) = [Key::Num1, Key::Num2, Key::Num3, Key::Num4]
                .iter()
                .position(|&k| input.is_key_pressed(k))
            {
                selected = i;
            }
        }
        controls.camera(&mut scene);
        scene.instances[0].mesh = selected;
        scene.instances[0].material.albedo = colors[selected];
        renderer.update(gpu, &scene)?;
        if verify {
            let pixel = gpu
                .submit_sample()?
                .ok_or_else(|| BackendError("Missing geometry sample".into()))?;
            println!(
                "F9 mesh {selected} triangles {} pixel {pixel:?}",
                meshes[selected].draw_count() / 3
            );
            assert!(pixel[..3].iter().any(|&value| value > 20));
            selected += 1;
            if selected == meshes.len() {
                break;
            }
        } else if !gpu.submit()? {
            break;
        }
    }
    gpu.release()
}
