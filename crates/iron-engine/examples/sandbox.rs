use engine::{
    AnimatedInstances, Camera, DrawMode, EngineResult, InputManager, Instance, Key, Material, Mesh,
    MouseButton, Scene, SceneRenderer, SceneThreading, SceneThreadingConfig, Vector3, Vertex,
    backend::{
        BackendError, GraphicsBackend, GraphicsResourceBackend, RendererBackend, VulkanBackend,
    },
};
use std::time::Instant;

const WAVE: &str = "
fn animate(index:u32, position:vec3<f32>, color:vec3<f32>, params:vec4<f32>)->mat2x3<f32>{
 let wave = 0.68*sin(position.x*0.19+position.z*0.13-params.x)
          + 0.32*sin(position.z*0.26-position.x*0.08+params.x*0.6);
 let t=wave*0.5+0.5;
 let rgb=vec3<f32>(0.025+0.48*t*t*t*t*t,0.06+0.86*t*t,0.38+0.54*t);
 return mat2x3<f32>(vec3<f32>(position.x,params.y*wave,position.z),rgb);
}
";

const SIDE: usize = 100;
const COUNT: usize = SIDE * SIDE;
const HELP: &str = "Fleches ou clic gauche + glisser : orbite | Molette ou Page haut/bas : zoom
1/2 : vitesse -/+ | 3/4 : amplitude -/+ | Espace : pause | V : VSync
R : reinitialiser | H : aide | Echap : quitter";

fn cube() -> EngineResult<Mesh> {
    let mut vertices = Vec::with_capacity(36);
    for axis in 0..3 {
        for sign in [-1.0, 1.0] {
            let mut normal = [0.0; 3];
            normal[axis] = sign;
            for (u, v) in [
                (-1., -1.),
                (1., -1.),
                (1., 1.),
                (-1., -1.),
                (1., 1.),
                (-1., 1.),
            ] {
                let mut position = normal;
                position[(axis + 1) % 3] = u * sign;
                position[(axis + 2) % 3] = v;
                vertices.push(Vertex { position, normal });
            }
        }
    }
    Mesh::new(vertices)
}

fn grid() -> EngineResult<Scene> {
    let camera = Camera::perspective(55_f32.to_radians(), 16. / 9., 0.1, 500.)
        .ok_or_else(|| BackendError("Invalid projection".into()))?;
    let mut scene = Scene {
        camera,
        instances: Vec::with_capacity(COUNT),
        shadows: false,
        bloom: 0.08,
        ..Scene::default()
    };
    for row in 0..SIDE {
        for col in 0..SIDE {
            let x = col as f32 - (SIDE - 1) as f32 * 0.5;
            let z = row as f32 - (SIDE - 1) as f32 * 0.5;
            scene.instances.push(Instance {
                mesh: 0,
                position: [x, 0., z],
                scale: 0.43,
                yaw: 0.,
                material: Material {
                    albedo: [0.02, 0.35, 0.88],
                    metallic: 0.22,
                    roughness: 0.36,
                    emission: 0.08,
                },
            });
        }
    }
    Ok(scene)
}

struct Controls {
    azimuth: f32,
    elevation: f32,
    radius: f32,
    speed: f32,
    amplitude: f32,
    paused: bool,
    phase: f32,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            azimuth: 0.52,
            elevation: 0.66,
            radius: 126.,
            speed: 1.,
            amplitude: 5.,
            paused: false,
            phase: 0.,
        }
    }
}

impl Controls {
    fn update(&mut self, input: &InputManager, dt: f32) {
        if input.is_key_pressed(Key::R) {
            *self = Self::default();
        }
        if input.is_key_pressed(Key::Space) {
            self.paused = !self.paused;
        }
        let axis = |a, b| f32::from(input.is_key_down(a)) - f32::from(input.is_key_down(b));
        self.azimuth += axis(Key::Right, Key::Left) * dt;
        self.elevation += axis(Key::Up, Key::Down) * dt;
        if input.is_mouse_button_down(MouseButton::Left) {
            let delta = input.mouse_delta();
            self.azimuth -= delta.x * 0.005;
            self.elevation += delta.y * 0.005;
        }
        self.elevation = self.elevation.clamp(0.06, 1.54);
        let zoom = axis(Key::PageDown, Key::PageUp) * dt - input.scroll_delta().y * 0.1;
        self.radius = (self.radius * zoom.exp()).clamp(8., 240.);
        self.speed = (self.speed + axis(Key::Num2, Key::Num1) * dt).clamp(0.1, 5.);
        self.amplitude = (self.amplitude + axis(Key::Num4, Key::Num3) * dt * 5.).clamp(0., 18.);
        if !self.paused {
            self.phase = (self.phase + dt * self.speed * 2.).rem_euclid(5. * std::f32::consts::TAU);
        }
    }

    fn camera(&self, scene: &mut Scene) {
        let (sin, cos) = self.azimuth.sin_cos();
        let (y, horizontal) = self.elevation.sin_cos();
        scene
            .camera
            .set_position(Vector3::new(sin * horizontal, y, cos * horizontal) * self.radius);
        scene
            .camera
            .look_at(Vector3::ZERO, Vector3::new(0., 1., 0.));
    }

    fn animate(&self, scene: &mut Scene) {
        for cube in &mut scene.instances {
            let [x, _, z] = cube.position;
            let wave = 0.68 * (x * 0.19 + z * 0.13 - self.phase).sin()
                + 0.32 * (z * 0.26 - x * 0.08 + self.phase * 0.6).sin();
            cube.position[1] = self.amplitude * wave;
            let t = wave * 0.5 + 0.5;
            cube.material.albedo = [
                0.025 + 0.48 * t.powi(5),
                0.06 + 0.86 * t * t,
                0.38 + 0.54 * t,
            ];
        }
    }
}

fn submitted(gpu: &VulkanBackend) -> u64 {
    gpu.device()
        .performance_snapshot()
        .map_or(0, |s| s.drawing.submitted_instances().saturating_sub(1))
}

fn main() -> EngineResult<()> {
    let verify = std::env::args().any(|a| a == "--verify");
    let mut gpu = VulkanBackend::with_validation(1280, 720, "Iron | 10 000 cubes", false, verify)?;
    let mut scene = grid()?;
    let mesh = cube()?;
    let benchmark = std::env::args().any(|a| a == "--benchmark");
    let parallel = std::env::args().any(|a| a == "--parallel");
    let cpu = parallel || std::env::args().any(|a| a == "--cpu");
    enum Path {
        Cpu(Box<SceneRenderer>),
        Gpu(AnimatedInstances),
    }
    let mut path = if cpu {
        let mut renderer = SceneRenderer::new(&mut gpu, &mesh, COUNT, DrawMode::Direct)?;
        if parallel {
            renderer.set_threading(Some(SceneThreading::new(SceneThreadingConfig {
                worker_count: 3,
                ..Default::default()
            })?));
        }
        Path::Cpu(Box::new(renderer))
    } else {
        Path::Gpu(AnimatedInstances::new(&mut gpu, &mesh, &scene, WAVE)?)
    };
    println!(
        "Animation {} | culling GPU {}",
        if parallel {
            "CPU x3"
        } else if cpu {
            "CPU"
        } else {
            "GPU"
        },
        !cpu
    );
    let mut controls = Controls::default();
    let mut vsync = false;
    println!(
        "{} | {COUNT} cubes | {} triangles | instancing\n{HELP}",
        gpu.device_name(),
        COUNT * mesh.vertex_count() / 3
    );
    let mut start = Instant::now();
    let mut previous = start;
    let mut frames = 0u64;
    let mut total = 0u64;
    let mut attempts = 0;
    let mut stats = gpu.statistics();
    let mut gpu_total = std::time::Duration::ZERO;
    let mut gpu_samples = 0;
    let mut first_pixel = None;
    let mut changed = false;
    let mut wide = None;
    let mut measured = Instant::now();
    while gpu.poll_events() && !gpu.input().is_key_pressed(Key::Escape) {
        let now = Instant::now();
        let dt = if verify || benchmark {
            1. / 60.
        } else {
            (now - previous).as_secs_f32().min(0.1)
        };
        previous = now;
        if gpu.input().is_key_pressed(Key::H) {
            println!("{HELP}");
        }
        if gpu.input().is_key_pressed(Key::V) {
            vsync = !vsync;
            gpu.set_vsync(vsync);
        }
        controls.update(gpu.input(), dt);
        if verify || benchmark {
            controls.radius = if total < 90 { 126. } else { 8. };
        }
        controls.camera(&mut scene);
        if total == 15 || total == 105 {
            measured = Instant::now();
        }
        match &mut path {
            Path::Gpu(renderer) => {
                renderer.update(
                    &mut gpu,
                    &scene.camera,
                    [controls.phase, controls.amplitude, 0., 0.],
                )?;
            }
            Path::Cpu(renderer) => {
                controls.animate(&mut scene);
                renderer.update(&mut gpu, &scene)?;
            }
        }
        if verify {
            attempts += 1;
            assert!(attempts <= 480);
            if total.is_multiple_of(30) {
                let Some(pixel) = gpu.submit_sample()? else {
                    continue;
                };
                changed |= pixel != *first_pixel.get_or_insert(pixel);
            } else if !gpu.submit()? {
                continue;
            }
        } else if !gpu.submit()? {
            std::thread::sleep(std::time::Duration::from_millis(16));
            continue;
        }
        frames += 1;
        total += 1;
        if (verify || benchmark) && (total == 90 || total == 180) {
            gpu.wait_for_submission()?;
            let fps = 75. / measured.elapsed().as_secs_f64();
            let mut args = [0; 8];
            gpu.read_storage(&mut args)?;
            let count = u32::from_ne_bytes(args[4..].try_into().unwrap()) as u64;
            assert_eq!(count, submitted(&gpu));
            assert!((1..=COUNT as u64).contains(&count));
            if total == 90 {
                wide = Some(count);
            } else if !cpu {
                assert!(count < wide.unwrap());
            }
            println!(
                "radius {} | {fps:.1} FPS | {count} instances",
                controls.radius
            );
        }
        let seconds = start.elapsed().as_secs_f64();
        if seconds >= 1. || (verify && total == 180) {
            let current = gpu.statistics();
            let fps = frames as f64 / seconds;
            let gpu_ms = gpu
                .device()
                .gpu_profiler_statistics()
                .and_then(|profiler| profiler.statistics("frame"))
                .and_then(|sample| {
                    let count = sample.sample_count() - gpu_samples;
                    let elapsed = sample.total_duration() - gpu_total;
                    gpu_samples = sample.sample_count();
                    gpu_total = sample.total_duration();
                    (count > 0).then(|| elapsed.as_secs_f64() * 1000. / count as f64)
                })
                .map_or_else(|| "n/d".to_owned(), |ms| format!("{ms:.2} ms"));
            let [w, h] = gpu.extent();
            let visible = submitted(&gpu);
            println!(
                "{visible}/{COUNT} cubes | {} triangles | {w}x{h} | {fps:.1} FPS | {:.2} ms/image | GPU moyen {gpu_ms} | {} draws/image | {} dispatch/image | VSync {vsync} | vitesse {:.1}x | amplitude {:.1} | pause {}",
                visible * 12,
                1000. / fps,
                (current.draws - stats.draws) / frames,
                (current.dispatches - stats.dispatches) / frames,
                controls.speed,
                controls.amplitude,
                controls.paused
            );
            stats = current;
            frames = 0;
            start = Instant::now();
        }
        if (verify || benchmark) && total == 180 {
            break;
        }
    }
    gpu.wait_for_submission()?;
    if verify {
        assert_eq!(total, 180);
        assert!(changed, "No change in sampled pixels");
        assert_eq!(gpu.statistics().draws, 2 * total);
        assert_eq!(gpu.statistics().dispatches, total);
        if let Path::Gpu(renderer) = &mut path {
            assert!(
                renderer
                    .update(&mut gpu, &scene.camera, [f32::NAN; 4])
                    .is_err()
            );
            let mut pixels = Vec::new();
            for radius in [126., 25., 8.] {
                controls.radius = radius;
                controls.camera(&mut scene);
                renderer.update(
                    &mut gpu,
                    &scene.camera,
                    [controls.phase, controls.amplitude, 0., 0.],
                )?;
                pixels.push(gpu.submit_sample()?.unwrap());
            }
            gpu.release()?;
            let mut reference = SceneRenderer::new(&mut gpu, &mesh, COUNT, DrawMode::Direct)?;
            assert!(renderer.update(&mut gpu, &scene.camera, [0.; 4]).is_err());
            controls.animate(&mut scene);
            for (radius, pixel) in [126., 25., 8.].into_iter().zip(pixels) {
                controls.radius = radius;
                controls.camera(&mut scene);
                reference.update(&mut gpu, &scene)?;
                let expected = gpu.submit_sample()?.unwrap();
                assert!(
                    expected.iter().zip(pixel).all(|(&a, b)| a.abs_diff(b) <= 2),
                    "radius {radius}: {expected:?} vs {pixel:?}"
                );
            }
            println!("CPU and GPU center pixels match at three zoom levels");
        }
        println!("Verified {COUNT} instances and {total} frames");
    }
    gpu.release()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_pauses_and_resumes() {
        let input = InputManager::new();
        let mut controls = Controls {
            paused: true,
            ..Default::default()
        };
        controls.update(&input, 0.1);
        assert_eq!(controls.phase, 0.);
        controls.paused = false;
        controls.update(&input, 0.1);
        assert!(controls.phase > 0.);
    }

    #[test]
    fn wave_preserves_grid_and_height_bounds() -> EngineResult<()> {
        let mut scene = grid()?;
        let controls = Controls::default();
        controls.animate(&mut scene);
        assert_eq!(scene.instances.len(), 10_000);
        for (i, cube) in scene.instances.iter().enumerate() {
            let [x, y, z] = cube.position;
            assert_eq!(x, (i % SIDE) as f32 - 49.5);
            assert_eq!(z, (i / SIDE) as f32 - 49.5);
            assert!(y.abs() <= controls.amplitude);
        }
        Ok(())
    }
}
