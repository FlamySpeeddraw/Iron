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
    box_mesh([1.; 3])
}
fn box_mesh(half: [f32; 3]) -> EngineResult<Mesh> {
    Mesh::from_geometry(&engine::Geometry::cuboid(Vector3::from_array(half))?)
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

#[path = "sandbox/geometry.rs"]
mod geometry;
#[cfg(test)]
#[path = "sandbox/hot_reload.rs"]
mod hot_reload;
#[cfg(test)]
#[path = "sandbox/importing.rs"]
mod importing;
#[cfg(test)]
#[path = "sandbox/markers.rs"]
mod markers;
#[path = "sandbox/optimization.rs"]
mod optimization;
#[path = "sandbox/particles.rs"]
mod particles;
#[path = "sandbox/skeleton.rs"]
mod skeleton;
#[cfg(test)]
#[path = "sandbox/streaming.rs"]
mod streaming;
#[path = "sandbox/terrain.rs"]
mod terrain;
#[path = "sandbox/tessellation.rs"]
mod tessellation;
const MODES: [Key; 12] = [
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
];
const MENU: &str = "F1 Index spatial + occlusion | F2 Vague GPU | F3 LOD | F4 Vague CPU | F5 Vague CPU parallele | F6 Ombres en cascade | F7 Particules GPU | F8 Animation squelettique | F9 Geometrie procedurale | F10 Terrain | F11 Tessellation | F12 Optimisation | Pause Capture GPU | Insert Performances | Home Page suivante | Tab Export graphe, ressources, shaders et diagnostics | Echap Quitter";

fn export_graph(
    gpu: &VulkanBackend,
    stem: &str,
) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/iron-graph");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(
        dir.join(format!("{stem}.diagnostics.txt")),
        gpu.diagnostics(None).to_string(),
    )?;
    let plan = gpu.frame_plan().ok_or("No active frame plan")?;
    let view = plan.visualization()?;
    std::fs::write(
        dir.join(format!("{stem}.shaders.txt")),
        gpu.inspect_shaders().to_string(),
    )?;
    std::fs::write(dir.join(format!("{stem}.dot")), view.to_dot())?;
    let mut report = gpu.device().inspect_resources().to_string();
    use std::fmt::Write;
    writeln!(
        report,
        "\nLogical resource estimates per frame (depth included, before aliasing)"
    )?;
    for item in view.inspect_resources(gpu.extent()) {
        write!(
            report,
            "{} {:?} | ",
            item.resource.name(),
            item.resource.descriptor()
        )?;
        if let Some(size) = item.estimated_bytes {
            write!(report, "{size} B")?;
        } else {
            write!(report, "unmeasured")?;
        }
        if let Some(slot) = item.allocation {
            write!(report, " | A{slot}")?;
        }
        if let Some(slot) = item.target {
            write!(report, " | T{slot}")?;
        }
        write!(report, " | reads={} writes={}", item.reads, item.writes)?;
        if let Some(state) = item.last_state {
            write!(report, " | last={state:?}")?;
        }
        writeln!(report)?;
        for &(index, mode) in item.accesses {
            let name = plan.pass_name(index).ok_or("Missing pass in active plan")?;
            writeln!(report, "  P{index} {name} {mode:?}")?;
        }
        if let Some(warning) = item.warning {
            writeln!(report, "  Warning: {warning:?}")?;
        }
    }
    std::fs::write(dir.join(format!("{stem}.resources.txt")), report)?;
    let path = dir.join(format!("{stem}.txt"));
    std::fs::write(&path, view.to_string())?;
    Ok(path)
}

fn running(gpu: &mut VulkanBackend) -> bool {
    if !gpu.poll_events() {
        return false;
    }
    if gpu.input().is_key_pressed(Key::Pause) {
        match gpu.request_gpu_capture() {
            Ok(()) => println!("GPU capture requested for the active window"),
            Err(error) => eprintln!("GPU capture unavailable: {error}"),
        }
    }
    if gpu.input().is_key_pressed(Key::Insert) {
        let hud = gpu.performance_overlay();
        hud.enabled = !hud.enabled;
    }
    if gpu.input().is_key_pressed(Key::Home) {
        let hud = gpu.performance_overlay();
        hud.pass_page = hud.pass_page.wrapping_add(1);
    }
    if gpu.input().is_key_pressed(Key::Tab) {
        match export_graph(gpu, "frame") {
            Ok(path) => println!("Render graph: {}", path.display()),
            Err(error) => eprintln!("Render graph export failed: {error}"),
        }
    }
    !gpu.input().is_key_pressed(Key::Escape)
        && !MODES.iter().any(|&key| gpu.input().is_key_pressed(key))
}

fn main() -> EngineResult<()> {
    let mut gpu = VulkanBackend::new(1280, 720, "Iron | Sandbox", false)?;
    run_sandbox(&mut gpu).inspect_err(|error| {
        use engine::backend::{DiagnosticArea, DiagnosticLevel};
        let mut report = gpu.diagnostics(None);
        report.record(
            DiagnosticArea::Application,
            DiagnosticLevel::Error,
            error.to_string(),
        );
        eprintln!("{report}");
    })
}

fn run_sandbox(gpu: &mut VulkanBackend) -> EngineResult<()> {
    if let Some(status) = gpu.gpu_capture_status() {
        println!(
            "{} attached, {} captures recorded, debug markers: {}",
            status.tool,
            status.completed,
            gpu.supports_debug_markers()
        );
    }
    let mut mode = Key::F6;
    loop {
        println!("{MENU}");
        gpu.set_vsync(false);
        match mode {
            Key::F12 => optimization::run(gpu, false)?,
            Key::F11 => tessellation::run(gpu, false)?,
            Key::F10 => terrain::run(gpu, false)?,
            Key::F9 => geometry::run(gpu, false)?,
            Key::F8 => skeleton::run(gpu, false)?,
            Key::F7 => particles::run(gpu)?,
            Key::F6 => shadows::run(gpu, false)?,
            Key::F1 => occlusion::run(gpu, false)?,
            Key::F3 => lod::run(gpu, false)?,
            _ => wave(gpu, mode, false)?,
        }
        let Some(next) = MODES.into_iter().find(|&k| gpu.input().is_key_pressed(k)) else {
            break;
        };
        if gpu.input().is_key_pressed(Key::Escape) {
            break;
        }
        mode = next;
    }
    Ok(())
}

fn wave(gpu: &mut VulkanBackend, mode: Key, verify: bool) -> EngineResult<()> {
    let mut scene = grid()?;
    let mesh = cube()?;
    let parallel = mode == Key::F5;
    let cpu = parallel || mode == Key::F4;
    let baseline = gpu.statistics();
    enum Path {
        Cpu(Box<SceneRenderer>),
        Gpu(AnimatedInstances),
    }
    let mut path = if cpu {
        let mut renderer = SceneRenderer::new(gpu, &mesh, COUNT, DrawMode::Direct)?;
        if parallel {
            renderer.set_threading(Some(SceneThreading::new(SceneThreadingConfig {
                worker_count: 3,
                ..Default::default()
            })?));
        }
        Path::Cpu(Box::new(renderer))
    } else {
        Path::Gpu(AnimatedInstances::new(gpu, &mesh, &scene, WAVE)?)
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
    while running(gpu) {
        let now = Instant::now();
        let dt = if verify {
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
        if verify {
            controls.radius = if total < 90 { 126. } else { 8. };
        }
        controls.camera(&mut scene);
        if total == 15 || total == 105 {
            measured = Instant::now();
        }
        match &mut path {
            Path::Gpu(renderer) => {
                renderer.update(
                    gpu,
                    &scene.camera,
                    [controls.phase, controls.amplitude, 0., 0.],
                )?;
            }
            Path::Cpu(renderer) => {
                controls.animate(&mut scene);
                renderer.update(gpu, &scene)?;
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
        if verify && (total == 90 || total == 180) {
            gpu.wait_for_submission()?;
            let fps = 75. / measured.elapsed().as_secs_f64();
            let mut args = [0; 8];
            gpu.read_storage(&mut args)?;
            let count = u32::from_ne_bytes(args[4..].try_into().unwrap()) as u64;
            assert_eq!(count, submitted(gpu));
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
            let visible = submitted(gpu);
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
        if verify && total == 180 {
            break;
        }
    }
    gpu.wait_for_submission()?;
    if verify {
        assert_eq!(total, 180);
        assert!(changed, "No change in sampled pixels");
        assert_eq!(gpu.statistics().draws - baseline.draws, 2 * total);
        assert_eq!(gpu.statistics().dispatches - baseline.dispatches, total);
        if let Path::Gpu(renderer) = &mut path {
            assert!(renderer.update(gpu, &scene.camera, [f32::NAN; 4]).is_err());
            let mut pixels = Vec::new();
            for radius in [126., 25., 8.] {
                controls.radius = radius;
                controls.camera(&mut scene);
                renderer.update(
                    gpu,
                    &scene.camera,
                    [controls.phase, controls.amplitude, 0., 0.],
                )?;
                pixels.push(gpu.submit_sample()?.unwrap());
            }
            gpu.release()?;
            let mut reference = SceneRenderer::new(gpu, &mesh, COUNT, DrawMode::Direct)?;
            assert!(renderer.update(gpu, &scene.camera, [0.; 4]).is_err());
            controls.animate(&mut scene);
            for (radius, pixel) in [126., 25., 8.].into_iter().zip(pixels) {
                controls.radius = radius;
                controls.camera(&mut scene);
                reference.update(gpu, &scene)?;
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
    gpu.release()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn check_inventory(gpu: &VulkanBackend) {
        let inventory = gpu.device().inspect_resources();
        let stats = inventory.statistics;
        assert_eq!(
            inventory.entries.len(),
            stats.live_resources + stats.deferred_resources
        );
        assert_eq!(
            inventory
                .entries
                .iter()
                .filter(|e| e.status == engine::ResourceStatus::Deferred)
                .count(),
            stats.deferred_resources
        );
        assert_eq!(
            inventory
                .entries
                .iter()
                .filter_map(|e| e.estimated_bytes)
                .sum::<u64>(),
            stats.estimated_gpu_bytes
        );
        assert_eq!(
            inventory
                .entries
                .iter()
                .filter(
                    |e| e.status != engine::ResourceStatus::Deferred && e.estimated_bytes.is_none()
                )
                .count(),
            stats.unmeasured_resources
        );
    }

    #[test]
    fn vulkan_scenes() -> EngineResult<()> {
        let mut gpu = VulkanBackend::with_validation(1280, 720, "Iron | Tests", false, true)?;
        use engine::backend::{DiagnosticArea, DiagnosticLevel};
        use engine::backend::{UploadBackend, UploadData};
        let startup = gpu.diagnostics(None);
        assert!(!startup.has_errors());
        assert!(
            startup
                .entries
                .iter()
                .any(|e| e.area == DiagnosticArea::Configuration
                    && e.message.contains(gpu.device_name()))
        );
        let initial = gpu.device().resource_statistics();
        let id = gpu.create_storage_buffer(64)?;
        let image = gpu.create_texture_rgba8([8, 8])?;
        gpu.begin_upload(UploadData::Storage(&[0; 32]))?;
        gpu.set_resource_budget(Some(engine::ResourceBudget::new(1)));
        let report = gpu.diagnostics(None);
        gpu.set_resource_budget(None);
        assert!(report.entries.iter().any(|e|e.area==DiagnosticArea::Resources && e.level==DiagnosticLevel::Warning));
        assert!(
            report
                .entries
                .iter()
                .any(|e| e.area == DiagnosticArea::Synchronization
                    && e.message.contains("upload outstanding=true"))
        );
        assert!(!report.has_errors());
        check_inventory(&gpu);
        let inventory = gpu.device().inspect_resources();
        assert!(inventory.entries.iter().any(
            |e| e.status == engine::ResourceStatus::Uploading && e.estimated_bytes == Some(32)
        ));
        assert_eq!(
            inventory.statistics.estimated_gpu_bytes,
            initial.estimated_gpu_bytes + 64 + 256 + 32
        );
        gpu.cancel_upload()?;
        gpu.destroy_texture(image)?;
        gpu.destroy_storage_buffer(id)?;
        assert_eq!(gpu.device().resource_statistics(), initial);
        skeleton::run(&mut gpu, true)?;
        skeleton::check_weights(&mut gpu)?;
        skeleton::check_morphs(&mut gpu)?;
        geometry::run(&mut gpu, true)?;
        terrain::run(&mut gpu, true)?;
        tessellation::run(&mut gpu, true)?;
        optimization::run(&mut gpu, true)?;
        importing::check(&mut gpu)?;
        particles::check(&mut gpu)?;
        shadows::run(&mut gpu, true)?;
        occlusion::run(&mut gpu, true)?;
        wave(&mut gpu, Key::F2, true)?;
        lod::run(&mut gpu, true)?;
        check_shader_reload(&mut gpu)
    }

    fn check_shader_reload(gpu: &mut VulkanBackend) -> EngineResult<()> {
        use engine::backend::{FrameProgram, ReloadBackend, ShaderSlot};
        let source = "@compute @workgroup_size(1) fn main() {}";
        gpu.prepare(&FrameProgram{
        compute:source,
        vertex:"@vertex fn main()->@builtin(position) vec4<f32>{return vec4<f32>(0.,0.,0.,1.);}",
        fragment:"@fragment fn main()->@location(0) vec4<f32>{return vec4<f32>(1.);}",
        image_size:[1,1],buffer_bytes:4,workgroups:[1;3],
        })?;
        let compute = |gpu: &VulkanBackend| {
            let inventory = gpu.inspect_shaders();
            let shader = inventory.groups[0]
                .shaders
                .iter()
                .find(|s| s.slot == Some(ShaderSlot::Compute))
                .unwrap();
            assert!(shader.spirv_bytes.is_some_and(|size| size > 0));
            (shader.source_crc32, shader.workgroup)
        };
        let original = compute(gpu);
        let before = gpu.inspect_shaders();
        let (successes, failures) = (before.reload.successes, before.reload.failures);
        assert!(gpu.replace_shader(ShaderSlot::Compute, "invalid").is_err());
        assert_eq!(compute(gpu), original);
        use engine::backend::{DiagnosticArea, DiagnosticLevel};
        let shader_warning = |gpu: &VulkanBackend| {
            gpu.diagnostics(None)
                .entries
                .iter()
                .any(|e| e.area == DiagnosticArea::Shaders && e.level == DiagnosticLevel::Warning)
        };
        assert!(shader_warning(gpu));
        let failed = gpu.inspect_shaders();
        assert_eq!(failed.reload.failures, failures + 1);
        assert!(failed.last_compile_error.is_some());
        assert!(failed.reload.last_error.is_some());
        gpu.replace_shader(
            ShaderSlot::Compute,
            "@compute @workgroup_size(2) fn main() {}",
        )?;
        assert_eq!(compute(gpu).1, Some([2, 1, 1]));
        assert!(!shader_warning(gpu));
        let loaded = gpu.inspect_shaders();
        assert_eq!(loaded.reload.successes, successes + 1);
        assert!(loaded.reload.last_error.is_none());
        let hits = loaded.cache_hits;
        gpu.replace_shader(ShaderSlot::Compute, source)?;
        assert_eq!(compute(gpu), original);
        assert_eq!(gpu.inspect_shaders().cache_hits, hits + 1);
        Ok(())
    }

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

mod lod {
    use super::*;
    use engine::{ComponentScene, LodChain, LodLevel, LodMetric, ModelComponent};

    fn sphere(rows: usize) -> EngineResult<Mesh> {
        let cols = rows * 2;
        let mut vertices = Vec::with_capacity(6 * cols * (rows - 1));
        let point = |x: usize, y: usize| {
            let (s, c) = ((x % cols) as f32 * std::f32::consts::TAU / cols as f32).sin_cos();
            let (v, r) = ((y as f32 / rows as f32 - 0.5) * std::f32::consts::PI).sin_cos();
            let position = [r * c, v, r * s];
            Vertex {
                position,
                normal: position,
            }
        };
        for y in 0..rows {
            for x in 0..cols {
                let (a, b, c, d) = (
                    point(x, y),
                    point(x + 1, y),
                    point(x + 1, y + 1),
                    point(x, y + 1),
                );
                if y > 0 {
                    vertices.extend([a, c, b]);
                }
                if y + 1 < rows {
                    vertices.extend([a, d, c]);
                }
            }
        }
        Mesh::new(vertices)
    }

    fn chain(metric: LodMetric, height: u32) -> EngineResult<LodChain> {
        let threshold = |distance| match metric {
            LodMetric::Distance => distance,
            LodMetric::ProjectedDiameter => height as f32 / distance,
        };
        LodChain::new(
            metric,
            vec![
                LodLevel {
                    mesh: 1,
                    threshold: threshold(10.),
                },
                LodLevel {
                    mesh: 2,
                    threshold: threshold(30.),
                },
            ],
            0.1,
        )
    }

    pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
        let meshes = [sphere(24)?, sphere(10)?, sphere(4)?];
        let mut scene = ComponentScene::new();
        scene.scene.shadows = false;
        scene.scene.camera =
            Camera::perspective(std::f32::consts::FRAC_PI_2, 16. / 9., 0.1, 500.).unwrap();
        let id = scene.create_entity("Sphere");
        let material = Material {
            albedo: [0.02, 0.5, 0.94],
            metallic: 0.25,
            roughness: 0.35,
            emission: 0.1,
        };
        scene
            .entity_mut(id)
            .unwrap()
            .set_model(ModelComponent::new(0, material));
        let height = gpu.extent()[1].max(1);
        for mode in [DrawMode::GpuDriven, DrawMode::Indirect, DrawMode::Direct] {
            let mut renderer = SceneRenderer::from_meshes(gpu, &meshes.each_ref(), 2, mode, None)?;
            renderer.set_cpu_culling(mode == DrawMode::Direct)?;
            if !verify {
                let mut metric = LodMetric::Distance;
                renderer.set_lod(0, Some(chain(metric, height)?))?;
                let mut controls = Controls {
                    radius: 8.,
                    ..Default::default()
                };
                let mut last = Instant::now();
                let mut report = last;
                let mut frames = 0u32;
                println!(
                    "LOD | M : distance / pixels | Molette ou Page haut/bas : zoom | Fleches : orbite | Echap : quitter"
                );
                while running(gpu) {
                    let dt = last.elapsed().as_secs_f32().min(0.1);
                    last = Instant::now();
                    if gpu.input().is_key_pressed(Key::M) {
                        metric = match metric {
                            LodMetric::Distance => LodMetric::ProjectedDiameter,
                            LodMetric::ProjectedDiameter => LodMetric::Distance,
                        };
                        renderer.set_lod(0, Some(chain(metric, height)?))?;
                    }
                    controls.update(gpu.input(), dt);
                    controls.camera(&mut scene.scene);
                    if !renderer.render_components(gpu, &mut scene)? {
                        std::thread::sleep(std::time::Duration::from_millis(16));
                        continue;
                    }
                    frames += 1;
                    if report.elapsed().as_secs_f32() >= 0.5 {
                        let level = renderer.model_lod(id).unwrap();
                        println!(
                            "{metric:?} | {:.1} | LOD {level} | {} triangles | {:.0} FPS",
                            controls.radius,
                            meshes[level].vertex_count() / 3,
                            frames as f32 / report.elapsed().as_secs_f32()
                        );
                        report = Instant::now();
                        frames = 0;
                    }
                }
                return gpu.release();
            }
            for partition in [
                engine::SpatialPartition::Bvh,
                engine::SpatialPartition::Octree,
            ] {
                renderer.set_spatial_partition(Some(partition));
                assert!(renderer.spatial_index().is_none());
                let parent = scene.create_entity("Parent");
                scene.set_parent(id, Some(parent))?;
                let area = engine::BoundingSphere::new(Vector3::ZERO, 1.).unwrap();
                for offset in [0., 20., 0.] {
                    scene.set_transform(
                        parent,
                        engine::Transform::from_position(Vector3::new(offset, 0., 0.)),
                    )?;
                    renderer.update_components(gpu, &mut scene)?;
                    let index = renderer.spatial_index().unwrap();
                    let mut matches = Vec::new();
                    index.query_sphere(area, |object| matches.push(object));
                    if offset == 0. {
                        assert_eq!(matches, [engine::SpatialObject::Entity(id)]);
                    } else {
                        assert!(matches.is_empty());
                    }
                }
                scene.set_parent(id, None)?;
                scene.destroy_entity(parent)?;
                scene.entity_mut(id).unwrap().set_enabled(false);
                renderer.update_components(gpu, &mut scene)?;
                assert!(renderer.spatial_index().unwrap().is_empty());
                scene.entity_mut(id).unwrap().set_enabled(true);
            }
            renderer.set_threading(Some(SceneThreading::new(SceneThreadingConfig {
                worker_count: 2,
                minimum_render_items: 2,
                ..Default::default()
            })?));
            for metric in [LodMetric::Distance, LodMetric::ProjectedDiameter] {
                renderer.set_lod(0, Some(chain(metric, height)?))?;
                let mut samples = [None; 3];
                for (distance, level) in [
                    (4., 0),
                    (10.4, 0),
                    (11.5, 1),
                    (9.5, 1),
                    (8.5, 0),
                    (36., 2),
                    (29., 2),
                    (26., 1),
                    (4., 0),
                ] {
                    gpu.poll_events();
                    scene
                        .scene
                        .camera
                        .set_position(Vector3::new(0., 0., distance));
                    renderer.update_components(gpu, &mut scene)?;
                    assert_eq!(renderer.model_lod(id), Some(level));
                    let pixel = gpu
                        .submit_sample()?
                        .ok_or_else(|| BackendError("Skipped LOD sample".into()))?;
                    if let Some((previous_distance, previous_pixel)) = samples[level] {
                        if previous_distance == distance {
                            assert_eq!(pixel, previous_pixel);
                        }
                    } else {
                        samples[level] = Some((distance, pixel));
                    }
                    let mut args = [0; 8];
                    gpu.read_storage(&mut args)?;
                    assert_eq!(
                        u32::from_ne_bytes(args[..4].try_into().unwrap()) as usize,
                        meshes[level].vertex_count()
                    );
                    assert_eq!(u32::from_ne_bytes(args[4..].try_into().unwrap()), 1);
                    assert_eq!(
                        gpu.device()
                            .performance_snapshot()
                            .unwrap()
                            .drawing
                            .submitted_triangles(),
                        (meshes[level].vertex_count() / 3) as u64 + 1
                    );
                }
                scene.scene.instances.push(Instance {
                    mesh: 0,
                    position: [3., 0., -40.],
                    scale: 1.,
                    yaw: 0.,
                    material,
                });
                renderer.update_components(gpu, &mut scene)?;
                assert_eq!(renderer.instance_lod(0), Some(2));
                assert_eq!(renderer.model_lod(id), Some(0));
                assert_eq!(renderer.preparation_stats().parallel_models, 2);
                assert_eq!(gpu.submit_sample()?, samples[0].map(|(_, pixel)| pixel));
                scene.scene.instances.clear();
                renderer.set_lod(0, None)?;
                for (level, sample) in samples.into_iter().enumerate() {
                    let (distance, expected) = sample.unwrap();
                    scene
                        .scene
                        .camera
                        .set_position(Vector3::new(0., 0., distance));
                    scene
                        .entity_mut(id)
                        .unwrap()
                        .set_model(ModelComponent::new(level, material));
                    renderer.update_components(gpu, &mut scene)?;
                    assert_eq!(renderer.model_lod(id), None);
                    assert_eq!(gpu.submit_sample()?, Some(expected));
                    scene.entity_mut(id).unwrap().model_mut().unwrap().hide();
                    renderer.update_components(gpu, &mut scene)?;
                    assert_ne!(gpu.submit_sample()?.unwrap(), expected);
                }
                scene
                    .entity_mut(id)
                    .unwrap()
                    .set_model(ModelComponent::new(0, material));
            }
            println!("Verified {mode:?} LOD distance, projected size, hysteresis and mixed levels");
            gpu.release()?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "sandbox/capture.rs"]
mod capture;

#[path = "sandbox/debug_draw.rs"]
mod debug_draw;

mod occlusion {
    use super::*;
    use engine::SpatialPartition;
    const HELP: &str = "P : BVH / octree / lineaire | D : volumes et frustum fige | O : Hi-Z | B : deplacer le mur | Espace : pause | Fleches / souris : orbite | Molette : zoom | V : VSync | R : reset";

    fn wall() -> Instance {
        Instance {
            mesh: 0,
            position: [0., 0., 55.],
            scale: 1.,
            yaw: 0.,
            material: Material {
                albedo: [0.78, 0.22, 0.055],
                metallic: 0.14,
                roughness: 0.56,
                emission: 0.04,
            },
        }
    }

    fn controls() -> Controls {
        Controls {
            radius: 135.,
            elevation: 0.15,
            azimuth: 0.,
            ..Default::default()
        }
    }

    pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
        let obstacle = box_mesh([32., 13., 0.5])?.with_occluder(true);
        let object = cube()?;
        let mut scene = grid()?;
        for instance in &mut scene.instances {
            instance.mesh = 1;
        }
        scene.instances.swap(0, 50 * SIDE + 73);
        scene.instances.insert(0, wall());
        let meshes = [&obstacle, &object];
        let mut renderer = SceneRenderer::from_meshes(
            gpu,
            &meshes,
            scene.instances.len(),
            DrawMode::Direct,
            None,
        )?;
        let mut debug = debug_draw::Overlay::default();
        let mut show_debug = verify;
        let mut partition = Some(SpatialPartition::Bvh);
        renderer.set_spatial_partition(partition);
        let mut camera = controls();
        let mut last = Instant::now();
        let mut report = last;
        let mut enabled = true;
        let mut open = false;
        let mut vsync = false;
        let mut frames = 0u32;
        let mut update_time = std::time::Duration::ZERO;
        let mut probe = true;
        let mut result = None;
        println!("{} | {COUNT} cubes + mur\n{HELP}", gpu.device_name());
        while running(gpu) {
            let dt = last.elapsed().as_secs_f32().min(0.1);
            last = Instant::now();
            let input = gpu.input();
            if input.is_key_pressed(Key::H) {
                println!("{MENU}\n{HELP}");
            }
            if input.is_key_pressed(Key::D) {
                show_debug = !show_debug;
                debug.reset();
            }
            if input.is_key_pressed(Key::P) {
                partition = match partition {
                    Some(SpatialPartition::Bvh) => Some(SpatialPartition::Octree),
                    Some(SpatialPartition::Octree) => None,
                    None => Some(SpatialPartition::Bvh),
                };
                renderer.set_spatial_partition(partition);
                frames = 0;
                update_time = std::time::Duration::ZERO;
                report = Instant::now();
            }
            if input.is_key_pressed(Key::O) {
                enabled = !enabled;
            }
            if input.is_key_pressed(Key::B) {
                open = !open;
            }
            camera.update(input, dt);
            if input.is_key_pressed(Key::R) {
                camera = controls();
                open = false;
            }
            if input.is_key_pressed(Key::V) {
                vsync = !vsync;
                gpu.set_vsync(vsync);
            }
            camera.camera(&mut scene);
            camera.animate(&mut scene);
            scene.instances[0] = wall();
            if open {
                scene.instances[0].position[0] = 105.;
            }
            renderer.set_cpu_culling(!probe)?;
            renderer.set_occlusion_culling(enabled && !probe)?;
            let started = Instant::now();
            renderer.update(gpu, &scene)?;
            let elapsed = started.elapsed();
            if let Some(sample) = gpu.poll_occlusion()? {
                result = Some(sample.passed);
            }
            if show_debug {
                debug.draw(gpu, &scene, renderer.spatial_index())?;
            }
            if probe {
                gpu.query_instance(1)?;
            }
            if !gpu.submit()? {
                std::thread::sleep(std::time::Duration::from_millis(16));
                continue;
            }
            update_time += elapsed;
            frames += 1;
            let seconds = report.elapsed().as_secs_f32();
            let sampled = probe;
            probe = false;
            if seconds >= 1. && !sampled {
                let stats = renderer.preparation_stats();
                let visible = stats.models - stats.cpu_culled - stats.occluded;
                if let Some(index) = renderer.spatial_index() {
                    let counters = index.stats();
                    let mut nearby = 0;
                    index.query_sphere(
                        engine::BoundingSphere::new(Vector3::ZERO, 10.).unwrap(),
                        |_| nearby += 1,
                    );
                    println!(
                        "{:?} | {} noeuds | frustum : {} noeuds, {} tests individuels | Hi-Z groupe : {} | rayon 10 : {nearby}",
                        index.partition(),
                        counters.nodes,
                        counters.frustum_nodes,
                        counters.frustum_objects,
                        counters.occlusion_grouped
                    );
                } else {
                    println!("Lineaire | {} tests individuels", stats.models);
                }
                let fps = frames as f32 / seconds;
                let ms = gpu
                    .device()
                    .performance_snapshot()
                    .and_then(|s| s.frame.gpu_time)
                    .map_or_else(
                        || "n/d".to_owned(),
                        |d| format!("{:.2} ms", d.as_secs_f64() * 1000.),
                    );
                let test = match result {
                    Some(true) => "visible",
                    Some(false) => "aucun pixel",
                    None => "en attente",
                };
                println!(
                    "{fps:.1} FPS | {:.2} ms/image | preparation {:.2} ms | GPU {ms} | Hi-Z {enabled} | hors champ {} | occultes {} | soumis {visible}/{} | {} triangles | sonde : {test} | VSync {vsync}",
                    1000. / fps,
                    update_time.as_secs_f64() * 1000. / frames as f64,
                    stats.cpu_culled,
                    stats.occluded,
                    stats.models,
                    visible * 12
                );
                update_time = std::time::Duration::ZERO;
                frames = 0;
                report = Instant::now();
                probe = true;
                if verify {
                    assert!(result.is_some());
                    assert!(renderer.spatial_index().is_some());
                    gpu.release()?;
                    return check(gpu, scene, &meshes);
                }
            }
        }
        if verify {
            return Err(BackendError("Spatial sandbox interrupted".into()));
        }
        gpu.release()
    }

    fn compare(
        gpu: &mut VulkanBackend,
        scene: &mut Scene,
        renderer: &mut SceneRenderer,
    ) -> EngineResult<()> {
        let mut camera = controls();
        renderer.set_cpu_culling(true)?;
        for radius in [135., 25.] {
            camera.radius = radius;
            camera.camera(scene);
            let mut reference = None;
            for partition in [
                None,
                Some(SpatialPartition::Bvh),
                Some(SpatialPartition::Octree),
            ] {
                renderer.set_spatial_partition(partition);
                let mut times = Vec::new();
                for frame in 0..24 {
                    camera.phase = frame as f32 * 0.035;
                    camera.animate(scene);
                    scene.instances[0] = wall();
                    let start = Instant::now();
                    renderer.update(gpu, scene)?;
                    if frame >= 3 {
                        times.push(start.elapsed());
                    }
                }
                times.sort_unstable();
                let pixel = gpu.submit_sample()?.unwrap();
                let count = submitted(gpu);
                let stats = renderer.preparation_stats();
                let spatial = renderer.spatial_index().map(|s| s.stats());
                println!(
                    "{partition:?} radius {radius}: median update {:?}, {count} submitted, {spatial:?}",
                    times[times.len() / 2]
                );
                assert_eq!(
                    (pixel, count, stats.cpu_culled),
                    *reference.get_or_insert((pixel, count, stats.cpu_culled))
                );
            }
        }
        renderer.set_spatial_partition(None);
        renderer.set_cpu_culling(false)?;
        let camera = controls();
        camera.camera(scene);
        camera.animate(scene);
        scene.instances[0] = wall();
        Ok(())
    }

    fn check(gpu: &mut VulkanBackend, mut scene: Scene, meshes: &[&Mesh]) -> EngineResult<()> {
        let camera = controls();
        camera.camera(&mut scene);
        camera.animate(&mut scene);
        scene.instances[0] = wall();
        for mode in [DrawMode::Direct, DrawMode::Indirect, DrawMode::GpuDriven] {
            let mut renderer =
                SceneRenderer::from_meshes(gpu, meshes, scene.instances.len(), mode, None)?;
            if mode == DrawMode::Direct {
                compare(gpu, &mut scene, &mut renderer)?;
                debug_draw::check(gpu)?;
            }
            renderer.set_spatial_partition(Some(if mode == DrawMode::Indirect {
                SpatialPartition::Bvh
            } else {
                SpatialPartition::Octree
            }));
            let mut blocked = None;
            for open in [false, true, false] {
                scene.instances[0].position[0] = if open { 105. } else { 0. };
                renderer.set_occlusion_culling(false)?;
                renderer.update(gpu, &scene)?;
                if mode == DrawMode::Direct {
                    assert!(gpu.query_instance(COUNT as u32 + 1).is_err());
                    gpu.query_instance(1)?;
                    assert!(gpu.query_instance(1).is_err());
                    assert!(gpu.submit()?);
                    let submission = gpu.statistics().submissions;
                    let start = Instant::now();
                    let sample = loop {
                        if let Some(result) = gpu.poll_occlusion()? {
                            break result;
                        }
                        assert!(start.elapsed().as_secs() < 5, "Occlusion query timed out");
                        std::thread::yield_now();
                    };
                    assert_eq!(sample.submission, submission);
                    assert_eq!(sample.instance, 1);
                    assert_eq!(sample.passed, open);
                    assert!(gpu.poll_occlusion()?.is_none());
                    renderer.update(gpu, &scene)?;
                } else {
                    assert!(gpu.query_instance(1).is_err());
                }
                let reference = gpu.submit_sample()?.unwrap();
                let before = submitted(gpu);
                if open {
                    assert_ne!(Some(reference), blocked);
                } else {
                    assert_eq!(reference, *blocked.get_or_insert(reference));
                }
                renderer.set_occlusion_culling(true)?;
                renderer.update(gpu, &scene)?;
                let stats = renderer.preparation_stats();
                assert_eq!(gpu.submit_sample()?, Some(reference));
                let after = submitted(gpu);
                if open {
                    assert_eq!(stats.occluded, 0);
                } else {
                    assert!(stats.occluded > 1000);
                    assert!(after < before);
                }
                println!(
                    "{mode:?} wall open {open} | Hi-Z {} | submitted {after}/{before}",
                    stats.occluded
                );
            }
            scene.instances[0].position[0] = 0.;
            let original = scene.instances[2].position;
            scene.instances[2].position[0] = 10000.;
            renderer.update(gpu, &scene)?;
            let stats = renderer.preparation_stats();
            assert!(stats.occluded > 1000);
            gpu.submit_sample()?.unwrap();
            assert_eq!(submitted(gpu) as usize + stats.occluded + 1, stats.models);
            if mode != DrawMode::GpuDriven {
                assert_eq!(stats.cpu_culled, 1);
            }
            scene.instances[2].position = original;
            if mode == DrawMode::Direct {
                renderer.update(gpu, &scene)?;
                gpu.query_instance(0)?;
                assert!(gpu.submit()?);
                gpu.release_deferred()?;
                assert!(gpu.poll_occlusion().is_err());
                gpu.wait_for_submission()?;
                assert_eq!(gpu.device().resource_statistics().deferred_resources, 0);
            } else {
                gpu.release()?;
            }
        }
        Ok(())
    }
}

mod shadows {
    use super::*;
    use engine::{CASCADE_COUNT, CascadeConfig, SHADOW_RESOLUTION};

    const HELP: &str = "U : illumination globale | B : brouillard local | I : eclairage volumetrique | D : profondeur de champ | N / L : mise au point | M : flou | K : TAA | J : SSR | G : SSAO | O : ombres | C : couleurs des cascades | F : filtre PCF | T : transitions | Espace : soleil fixe/mobile | V : VSync | Fleches / souris : orbite | Molette : zoom | R : reset";

    fn marking() -> engine::Decal {
        engine::Decal {
            center: Vector3::ZERO,
            normal: Vector3::Y,
            tangent: Vector3::X,
            half_extents: Vector3::new(2., 2., 0.18),
            shape: engine::DecalShape::Ring,
            material: Material {
                albedo: [0.02, 0.65, 0.9],
                metallic: 0.25,
                roughness: 0.4,
                emission: 0.35,
            },
            opacity: 0.9,
        }
    }

    fn courtyard() -> EngineResult<Scene> {
        let mut scene = Scene {
            camera: Camera::perspective(52f32.to_radians(), 16. / 9., 0.5, 250.).unwrap(),
            sun: [-0.8, 1., -0.5],
            intensity: 5.,
            bloom: 0.,
            ..Scene::default()
        };
        let mut add = |mesh, position, scale, albedo| {
            scene.instances.push(Instance {
                mesh,
                position,
                scale,
                yaw: 0.,
                material: Material {
                    albedo,
                    metallic: 0.08,
                    roughness: 0.67,
                    emission: 0.,
                },
            })
        };
        for z in -8..=4 {
            for x in -5..=5 {
                let shade = if (x + z) % 2 == 0 { 0.52 } else { 0.42 };
                add(
                    0,
                    [x as f32 * 8., -0.12, z as f32 * 8.],
                    1.,
                    [shade, shade * 0.94, shade * 0.84],
                );
            }
        }
        for row in 0..10 {
            let z = -2.25 - 6. * row as f32;
            for x in [-3.6, 3.6] {
                add(
                    1,
                    [x, 3., z],
                    1.,
                    if x < 0. {
                        [0.67, 0.19, 0.07]
                    } else {
                        [0.04, 0.29, 0.34]
                    },
                );
                for h in [0.27, 5.95] {
                    add(2, [x, h, z], 1., [0.8, 0.63, 0.4]);
                }
            }
        }
        Ok(scene)
    }

    fn view() -> Controls {
        Controls {
            radius: 15.,
            azimuth: 0.,
            elevation: 0.4,
            paused: true,
            ..Default::default()
        }
    }

    pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
        let meshes = [
            box_mesh([4., 0.12, 4.])?,
            box_mesh([1.25, 3., 1.25])?,
            box_mesh([1.48, 0.27, 1.48])?,
        ];
        let mut scene = courtyard()?;
        use engine::GraphicsQuality;
        let (mut renderer, quality) = SceneRenderer::with_quality(
            gpu,
            &meshes.each_ref(),
            scene.instances.len(),
            DrawMode::GpuDriven,
            None,
            GraphicsQuality::High,
        )?;
        let high = quality.selected == GraphicsQuality::High;
        let deferred = quality.selected != GraphicsQuality::Low;
        println!("F6 | {quality:?}");
        renderer.set_decals(&[marking()])?;
        let mut ssao = true;
        let mut ssr = true;
        let fog = [
            engine::FogVolume {
                center: Vector3::new(0., 1., -10.),
                shape: engine::FogShape::Box {
                    half_extents: Vector3::new(9., 1.5, 17.),
                },
                density: 0.065,
                scattering: Vector3::new(0.5, 0.72, 1.),
                absorption: Vector3::new(0.32, 0.16, 0.04),
            },
            engine::FogVolume {
                center: Vector3::new(-3., 2., -3.),
                shape: engine::FogShape::Sphere { radius: 3. },
                density: 0.12,
                scattering: Vector3::new(1., 0.68, 0.3),
                absorption: Vector3::new(0.04, 0.14, 0.3),
            },
        ];
        let mut local_fog = high && !verify;
        let mut gi = local_fog;
        let mut volume = local_fog;
        let mut focus = 15.0_f32;
        let mut dof = local_fog;
        let mut blur = local_fog;
        let mut taa = local_fog;
        if high {
            if local_fog {
                renderer.set_fog_volumes(&fog)?;
            }
            renderer.set_global_illumination(6., 0.25, if gi { 1. } else { 0. }, 4)?;
            renderer.set_volumetric_lighting(if volume { 0.025 } else { 0. }, 0.35, 80.)?;
            renderer.set_depth_of_field(focus, if dof { 0.35 } else { 0. })?;
            renderer.set_motion_blur(if blur { 0.5 } else { 0. })?;
            renderer.set_taa(taa)?;
        }
        let mut config = CascadeConfig {
            max_distance: 80.,
            split_lambda: 0.6,
            ..Default::default()
        };
        renderer.set_cascade_config(config)?;
        let mut camera = view();
        let mut last = Instant::now();
        let mut report = last;
        let mut frames = 0;
        let mut vsync = false;
        let help = match quality.selected {
            GraphicsQuality::High => HELP,
            GraphicsQuality::Medium => "F6 | SSAO G | ombres O | cascades C | filtre F | VSync V",
            GraphicsQuality::Low => "F6 | ombres O | cascades C | filtre F | VSync V",
        };
        println!("{help}");
        while running(gpu) {
            let dt = last.elapsed().as_secs_f32().min(0.1);
            last = Instant::now();
            let input = gpu.input();
            if high {
                if input.is_key_pressed(Key::B) {
                    local_fog = !local_fog;
                    renderer.set_fog_volumes(if local_fog { &fog } else { &[] })?;
                    println!("Local fog {local_fog}");
                }
                if input.is_key_pressed(Key::U) {
                    gi = !gi;
                    renderer.set_global_illumination(6., 0.25, if gi { 1. } else { 0. }, 4)?;
                    println!("Diffuse GI {gi}");
                }
                if input.is_key_pressed(Key::I) {
                    volume = !volume;
                    renderer.set_volumetric_lighting(if volume { 0.025 } else { 0. }, 0.35, 80.)?;
                    println!("Volumetric lighting {volume}");
                }
                if input.is_key_pressed(Key::D)
                    || input.is_key_pressed(Key::N)
                    || input.is_key_pressed(Key::L)
                {
                    if input.is_key_pressed(Key::D) {
                        dof = !dof;
                    }
                    if input.is_key_pressed(Key::N) {
                        focus = (focus / 1.5).max(0.5);
                    }
                    if input.is_key_pressed(Key::L) {
                        focus = (focus * 1.5).min(250.);
                    }
                    renderer.set_depth_of_field(focus, if dof { 0.35 } else { 0. })?;
                    println!("Depth of field {dof}, focus {focus:.2}");
                }
                if input.is_key_pressed(Key::M) {
                    blur = !blur;
                    renderer.set_motion_blur(if blur { 0.5 } else { 0. })?;
                    println!("Motion blur {blur}");
                }
                if input.is_key_pressed(Key::K) {
                    taa = !taa;
                    renderer.set_taa(taa)?;
                    println!("TAA {taa}");
                }
                if input.is_key_pressed(Key::J) {
                    ssr = !ssr;
                    renderer.set_ssr(30., 0.25, if ssr { 1. } else { 0. })?;
                    println!("SSR {ssr}");
                }
            }
            if deferred && input.is_key_pressed(Key::G) {
                ssao = !ssao;
                renderer.set_ssao(2., 0.04, if ssao { 2. } else { 0. })?;
                println!("SSAO {ssao}");
            }
            if input.is_key_pressed(Key::O) {
                scene.shadows = !scene.shadows;
            }
            if input.is_key_pressed(Key::C) {
                config.visualize = !config.visualize;
            }
            if input.is_key_pressed(Key::F) {
                config.filter_radius = (config.filter_radius + 1) % 3;
            }
            if input.is_key_pressed(Key::T) {
                config.transition = if config.transition > 0. { 0. } else { 0.15 };
            }
            if input.is_key_pressed(Key::H) {
                println!("{MENU}\n{help}");
            }
            camera.update(input, dt);
            if input.is_key_pressed(Key::R) {
                camera = view();
            }
            if input.is_key_pressed(Key::V) {
                vsync = !vsync;
                gpu.set_vsync(vsync);
            }
            let (s, c) = (camera.phase * 0.2).sin_cos();
            scene.sun = [-0.8 * c + 0.5 * s, 1., -0.5 * c - 0.8 * s];
            camera.camera(&mut scene);
            renderer.set_cascade_config(config)?;
            if !renderer.render(gpu, &scene)? {
                std::thread::sleep(std::time::Duration::from_millis(16));
                continue;
            }
            frames += 1;
            if verify {
                if !high {
                    let plan = gpu.frame_plan().unwrap();
                    let has_pass = |name| {
                        (0..plan.compiled().pass_count()).any(|i| plan.pass_name(i) == Some(name))
                    };
                    assert_eq!(has_pass("SSAO"), deferred);
                    assert!(!has_pass("TAA"));
                    gpu.wait_for_submission()?;
                    assert!(!gpu.diagnostics(None).has_errors());
                    return gpu.release();
                }
                check(gpu, &mut renderer, &mut scene, config)?;
                return compare_paths(gpu, &meshes.each_ref());
            }
            let elapsed = report.elapsed().as_secs_f32();
            if elapsed >= 1. {
                let splits = renderer
                    .cascades()
                    .map(|levels| levels.map(|c| c.far.round()));
                let side = 2 * config.filter_radius + 1;
                let ms = gpu
                    .device()
                    .gpu_profiler_statistics()
                    .and_then(|p| p.statistics("pass/CascadedShadows"))
                    .map_or_else(
                        || "n/d".to_owned(),
                        |p| format!("{:.3} ms", p.average_duration().as_secs_f64() * 1000.),
                    );
                let gi_ms = gpu
                    .device()
                    .gpu_profiler_statistics()
                    .and_then(|p| p.statistics("pass/DiffuseGI"))
                    .map_or_else(
                        || "n/d".to_owned(),
                        |p| format!("{:.3} ms", p.average_duration().as_secs_f64() * 1000.),
                    );
                println!(
                    "{:.1} FPS | {:.2} ms/image | GI (moy.) {gi_ms} | passe ombres (moy.) {ms} | seuils {splits:?} | PCF {side}x{side} | transition {:.0}% | VSync {vsync}",
                    frames as f32 / elapsed,
                    elapsed * 1000. / frames as f32,
                    config.transition * 100.
                );
                frames = 0;
                report = Instant::now();
            }
        }
        gpu.release()
    }

    fn edge_scene() -> EngineResult<Scene> {
        let mut scene = courtyard()?;
        scene.instances.truncate(2);
        scene.intensity = 0.;
        scene.shadows = false;
        for (i, item) in scene.instances.iter_mut().enumerate() {
            item.mesh = 1;
            item.position = [i as f32 * 2.5 - 1.25 + 0.03, 2., 1.75];
            item.material = Material {
                albedo: if i == 0 { [1., 0., 0.] } else { [0., 0., 1.] },
                roughness: 1.,
                metallic: 0.,
                emission: 1.,
            };
        }
        Ok(scene)
    }
    fn check_fog(
        gpu: &mut VulkanBackend,
        renderer: &mut SceneRenderer,
        scene: &Scene,
        clear: [u8; 4],
    ) -> EngineResult<()> {
        use engine::{FogShape, FogVolume, MAX_FOG_VOLUMES};
        let sphere = FogVolume {
            center: Vector3::new(0., 0., 5.),
            shape: FogShape::Sphere { radius: 1. },
            density: 0.5,
            scattering: Vector3::X,
            absorption: Vector3::ZERO,
        };
        let mut slab = FogVolume {
            shape: FogShape::Box {
                half_extents: Vector3::ONE,
            },
            ..sphere
        };
        renderer.set_fog_volumes(&[sphere])?;
        let red = sample(gpu, renderer, scene)?;
        assert!(red[0] > clear[0].saturating_add(50));
        assert_eq!(&red[1..], &clear[1..]);
        assert!(
            renderer
                .set_fog_volumes(&[sphere; MAX_FOG_VOLUMES + 1])
                .is_err()
        );
        assert_eq!(sample(gpu, renderer, scene)?, red);
        renderer.set_fog_volumes(&[slab])?;
        let equivalent = sample(gpu, renderer, scene)?;
        assert!(equivalent[0].abs_diff(red[0]) <= 1);
        let thin = FogVolume {
            shape: FogShape::Box {
                half_extents: Vector3::new(1., 1., 0.01),
            },
            density: 50.,
            ..slab
        };
        renderer.set_volumetric_lighting(0.05, 0., 12.)?;
        renderer.set_fog_volumes(&[])?;
        let global = sample(gpu, renderer, scene)?;
        renderer.set_fog_volumes(&[thin])?;
        let combined = sample(gpu, renderer, scene)?;
        assert!(combined[0] > global[0]);
        assert_eq!(&combined[1..], &global[1..]);
        renderer.set_volumetric_lighting(0., 0., 12.)?;
        assert!(sample(gpu, renderer, scene)?[0].abs_diff(red[0]) <= 1);
        slab.scattering = Vector3::ZERO;
        slab.absorption = Vector3::X;
        renderer.set_fog_volumes(&[sphere, slab])?;
        let absorbed = sample(gpu, renderer, scene)?;
        renderer.set_fog_volumes(&[slab, sphere])?;
        assert_eq!(sample(gpu, renderer, scene)?, absorbed);
        assert!(absorbed[0] < red[0] && absorbed[0] > clear[0]);
        slab.center.z = -3.;
        renderer.set_fog_volumes(&[slab])?;
        assert_eq!(sample(gpu, renderer, scene)?, clear);
        renderer.set_fog_volumes(&[FogVolume {
            center: Vector3::new(0., 0., 9.),
            ..sphere
        }])?;
        let inside = sample(gpu, renderer, scene)?;
        assert!(inside[0] > clear[0] && inside[0] < red[0]);
        renderer.set_fog_volumes(&[])?;
        assert_eq!(sample(gpu, renderer, scene)?, clear);
        println!("Fog clear {clear:?}, sphere {red:?}, absorption {absorbed:?}, inside {inside:?}");
        Ok(())
    }

    fn check_volumetric_lighting(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        use engine::{LightAttenuation, LightComponent, PointLight, SpotLight};
        let mut scene = edge_scene()?;
        scene.instances[0].position = [0., 0., 0.];
        scene.instances[1].position = [3., 0., 5.];
        for item in &mut scene.instances {
            item.material = Material {
                albedo: [0.; 3],
                metallic: 1.,
                roughness: 1.,
                emission: 0.,
            };
        }
        let mut camera = view();
        camera.radius = 9.;
        camera.elevation = 0.;
        camera.camera(&mut scene);
        scene.sun = [1., 0., 0.];
        scene.intensity = 8.;
        scene.shadows = false;
        let mut renderer =
            SceneRenderer::deferred_volumetric_lighting(gpu, meshes, 2, DrawMode::Direct, None)?;
        renderer.set_taa(false)?;
        renderer.set_ssao(2., 0.04, 0.)?;
        renderer.set_ssr(30., 0.25, 0.)?;
        renderer.set_motion_blur(0.)?;
        renderer.set_depth_of_field(6., 0.)?;
        assert!(renderer.set_volumetric_lighting(0.1, 1., 10.).is_err());
        renderer.set_volumetric_lighting(0., 0., 12.)?;
        let off = sample(gpu, &mut renderer, &scene)?;
        check_fog(gpu, &mut renderer, &scene, off)?;
        renderer.set_volumetric_lighting(0.1, 0., 12.)?;
        let lit = sample(gpu, &mut renderer, &scene)?;
        scene.shadows = true;
        let shadow = sample(gpu, &mut renderer, &scene)?;
        println!("Volume off {off:?}, lit {lit:?}, shadow {shadow:?}");
        assert!(lit[0] > shadow[0].saturating_add(5) && shadow[0] > off[0]);
        scene.shadows = false;
        let position = Vector3::new(1., 0., 5.);
        let point = LightComponent::point(PointLight::new(
            position,
            Vector3::X,
            10.,
            LightAttenuation::NONE,
        ));
        let spot = |direction| {
            LightComponent::spot(SpotLight {
                position,
                direction,
                color: Vector3::Y,
                intensity: 25.,
                inner_angle: 0.4,
                outer_angle: 0.8,
                attenuation: LightAttenuation::NONE,
            })
        };
        let mut local = |direction| -> EngineResult<_> {
            renderer.update_lit(gpu, &scene, &[point, spot(direction)])?;
            gpu.submit_sample()?
                .ok_or_else(|| BackendError("Missing volume sample".into()))
        };
        let away = local(Vector3::X)?;
        let toward = local(-Vector3::X)?;
        println!("Volume point {away:?}, spot {toward:?}");
        assert!(away[0] > away[1].saturating_add(50) && toward[1] > away[1].saturating_add(30));
        renderer.set_taa(true)?;
        scene.shadows = true;
        let mut spans = [0; 2];
        for (index, span) in spans.iter_mut().enumerate() {
            let mut values = [0; 8];
            for value in &mut values {
                if index == 0 {
                    renderer.reset_history();
                }
                *value = sample(gpu, &mut renderer, &scene)?[0];
                assert!(*value > off[0] && *value < lit[0]);
            }
            *span = values.iter().max().unwrap() - values.iter().min().unwrap();
            println!("Volume history={} {values:?}", index == 1);
        }
        assert!(spans[1] <= spans[0]);
        gpu.release()
    }

    fn check_depth_of_field(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = edge_scene()?;
        let mut camera = view();
        camera.radius = 9.;
        camera.elevation = 0.;
        camera.camera(&mut scene);
        let mut renderer =
            SceneRenderer::deferred_depth_of_field(gpu, meshes, 2, DrawMode::Direct, None)?;
        renderer.set_taa(false)?;
        renderer.set_motion_blur(0.)?;
        renderer.set_ssr(30., 0.25, 0.)?;
        renderer.set_ssao(2., 0.04, 0.)?;
        assert!(renderer.set_depth_of_field(0., 0.4).is_err());
        assert!(renderer.set_depth_of_field(6., f32::NAN).is_err());
        renderer.set_depth_of_field(3., 0.)?;
        let off = sample(gpu, &mut renderer, &scene)?;
        renderer.set_depth_of_field(6., 0.4)?;
        let sharp = sample(gpu, &mut renderer, &scene)?;
        renderer.set_depth_of_field(12., 0.4)?;
        let near = sample(gpu, &mut renderer, &scene)?;
        renderer.set_depth_of_field(3., 0.4)?;
        let far = sample(gpu, &mut renderer, &scene)?;
        println!("DoF off {off:?}, sharp {sharp:?}, near {near:?}, far {far:?}");
        assert_eq!(sharp, off);
        for pixel in [near, far] {
            assert!(pixel[2] > sharp[2].saturating_add(20) && pixel[0] < sharp[0]);
        }
        scene.instances[0].position[0] = 0.;
        scene.instances[1].position[2] += 3.;
        scene.instances[1].position[0] = 1.22;
        let foreground = sample(gpu, &mut renderer, &scene)?;
        renderer.set_depth_of_field(3., 0.)?;
        let foreground_reference = sample(gpu, &mut renderer, &scene)?;
        assert_eq!(foreground, foreground_reference);
        scene.instances[1].position[0] = 1.28;
        let background = sample(gpu, &mut renderer, &scene)?;
        renderer.set_depth_of_field(6., 0.4)?;
        let overlap = sample(gpu, &mut renderer, &scene)?;
        println!("DoF foreground edge {foreground:?}, overlap {overlap:?}");
        assert_eq!(background, sharp);
        assert!(overlap[2] > background[2].saturating_add(20));
        gpu.release()
    }

    fn check_motion_blur(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = edge_scene()?;
        let mut camera = view();
        camera.radius = 9.;
        camera.camera(&mut scene);
        let mut renderer =
            SceneRenderer::deferred_motion_blur(gpu, meshes, 2, DrawMode::Direct, None)?;
        renderer.set_taa(false)?;
        renderer.set_ssao(2., 0.04, 0.)?;
        renderer.set_ssr(30., 0.25, 0.)?;
        assert!(renderer.set_motion_blur(f32::NAN).is_err());
        renderer.set_motion_blur(1.)?;
        let initial = sample(gpu, &mut renderer, &scene)?;
        assert_eq!(initial, sample(gpu, &mut renderer, &scene)?);
        for item in &mut scene.instances {
            item.position[0] += 0.4;
        }
        sample(gpu, &mut renderer, &scene)?;
        for item in &mut scene.instances {
            item.position[0] -= 0.4;
        }
        let object = sample(gpu, &mut renderer, &scene)?;
        camera.azimuth = 0.13;
        camera.camera(&mut scene);
        sample(gpu, &mut renderer, &scene)?;
        camera.azimuth = 0.;
        camera.camera(&mut scene);
        let moving = sample(gpu, &mut renderer, &scene)?;
        println!("Motion blur static {initial:?}, object {object:?}, camera {moving:?}");
        for pixel in [object, moving] {
            assert!(pixel[2] > initial[2].saturating_add(20) && pixel[0] < initial[0]);
        }
        renderer.set_motion_blur(0.)?;
        assert_eq!(initial, sample(gpu, &mut renderer, &scene)?);
        renderer.set_taa(true)?;
        let mut reference = [[0; 4]; 8];
        for pixel in &mut reference {
            *pixel = sample(gpu, &mut renderer, &scene)?;
        }
        renderer.reset_history();
        renderer.set_motion_blur(1.)?;
        for pixel in reference {
            assert_eq!(pixel, sample(gpu, &mut renderer, &scene)?);
        }
        gpu.release()
    }

    fn check_taa(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = courtyard()?;
        scene.instances.truncate(2);
        scene.instances[0].position = [0., -0.12, 0.];
        scene.instances[1].mesh = 1;
        scene.instances[1].position = [0., 3., 3.];
        scene.instances[1].material = Material {
            albedo: [1., 0., 0.],
            roughness: 1.,
            metallic: 0.,
            emission: 3.,
        };
        scene.intensity = 0.;
        scene.shadows = false;
        let mut camera = view();
        camera.radius = 9.;
        camera.camera(&mut scene);
        let mut renderer = SceneRenderer::deferred_taa(gpu, meshes, 2, DrawMode::Direct, None)?;
        renderer.set_ssao(2., 0.04, 0.)?;
        renderer.set_ssr(30., 0.25, 0.)?;
        for j in 0..8 {
            camera.azimuth = j as f32 * 0.01;
            camera.camera(&mut scene);
            scene.instances[1].position[0] = j as f32 * 0.05;
            assert!(sample(gpu, &mut renderer, &scene)?[0] > 220);
        }
        scene.instances[1].position[0] = 12.;
        let revealed = sample(gpu, &mut renderer, &scene)?;
        renderer.reset_history();
        let cleared = sample(gpu, &mut renderer, &scene)?;
        renderer.set_taa(false)?;
        let off = sample(gpu, &mut renderer, &scene)?;
        println!("TAA disocclusion {revealed:?}, reset {cleared:?}, disabled {off:?}");
        assert!(revealed[0] < 150);
        for pixel in [revealed, cleared] {
            assert!(pixel.iter().zip(off).all(|(a, b)| a.abs_diff(b) <= 2));
        }
        camera.azimuth = 0.;
        camera.camera(&mut scene);
        let mut edge = marking();
        edge.shape = engine::DecalShape::Rectangle;
        edge.opacity = 1.;
        edge.material = scene.instances[1].material;
        edge.center.x =
            edge.half_extents.x + camera.radius * 26f32.to_radians().tan() / gpu.extent()[1] as f32;
        renderer.set_decals(&[edge])?;
        renderer.set_taa(true)?;
        let mut ranges = [0; 2];
        for (index, range) in ranges.iter_mut().enumerate() {
            let mut values = [0; 8];
            for v in &mut values {
                if index == 0 {
                    renderer.reset_history();
                }
                *v = sample(gpu, &mut renderer, &scene)?[0];
            }
            println!("TAA edge history={} {values:?}", index == 1);
            *range = values.iter().max().unwrap() - values.iter().min().unwrap();
        }
        assert!(ranges[0] > 50 && ranges[1] < ranges[0]);
        gpu.release()
    }

    fn check_gi(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = courtyard()?;
        scene.instances.truncate(2);
        scene.instances[0].position = [0., -0.12, 0.];
        scene.instances[0].material = Material {
            albedo: [0.85; 3],
            roughness: 1.,
            metallic: 0.,
            emission: 0.,
        };
        scene.instances[1].mesh = 1;
        scene.instances[1].position = [0., 3., -1.85];
        scene.instances[1].material = Material {
            albedo: [1., 0., 0.],
            roughness: 1.,
            metallic: 0.,
            emission: 3.,
        };
        scene.intensity = 0.;
        scene.shadows = false;
        let mut camera = view();
        camera.radius = 6.;
        camera.camera(&mut scene);
        let mut renderer =
            SceneRenderer::deferred_global_illumination(gpu, meshes, 2, DrawMode::Direct, None)?;
        renderer.set_taa(false)?;
        renderer.set_motion_blur(0.)?;
        renderer.set_depth_of_field(6., 0.)?;
        renderer.set_ssr(30., 0.25, 0.)?;
        renderer.set_ssao(2., 0.04, 0.)?;
        renderer.set_volumetric_lighting(0., 0., 80.)?;
        assert!(renderer.set_global_illumination(6., 0.25, 1., 0).is_err());
        renderer.set_global_illumination(6., 0.25, 0., 16)?;
        let baseline = sample(gpu, &mut renderer, &scene)?;
        renderer.set_global_illumination(6., 0.25, 1., 16)?;
        let red = sample(gpu, &mut renderer, &scene)?;
        scene.instances[1].material.albedo = [0., 1., 0.];
        let green = sample(gpu, &mut renderer, &scene)?;
        println!("GI IBL {baseline:?}, red {red:?}, green {green:?}");
        assert!(
            red[0] > baseline[0].saturating_add(15) && green[1] > baseline[1].saturating_add(15)
        );
        scene.instances[0].material.metallic = 1.;
        let metal = sample(gpu, &mut renderer, &scene)?;
        let source = scene.instances.pop().unwrap();
        assert_eq!(sample(gpu, &mut renderer, &scene)?, metal);
        scene.instances[0].material.metallic = 0.;
        assert_eq!(sample(gpu, &mut renderer, &scene)?, baseline);
        scene.instances.push(source);
        renderer.set_taa(true)?;
        for rays in [1, 4, 8] {
            renderer.set_global_illumination(6., 0.25, 1., rays)?;
            for _ in 0..3 {
                sample(gpu, &mut renderer, &scene)?;
            }
            gpu.wait_for_submission()?;
            let timing = |gpu: &VulkanBackend, name: &str| {
                gpu.device()
                    .gpu_profiler_statistics()
                    .and_then(|p| p.statistics(name))
                    .map(|s| (s.sample_count(), s.total_duration()))
            };
            let before = timing(gpu, "pass/DiffuseGI");
            let filter = timing(gpu, "pass/FilterGI");
            for _ in 0..12 {
                sample(gpu, &mut renderer, &scene)?;
            }
            gpu.wait_for_submission()?;
            if let (Some((n0, t0)), Some((n1, t1))) = (before, timing(gpu, "pass/DiffuseGI")) {
                assert!(n1 > n0);
                if let (Some((a, t)), Some((b, u))) = (filter, timing(gpu, "pass/FilterGI")) {
                    assert!(b > a);
                    println!(
                        "GI filter {:.3} ms",
                        (u - t).as_secs_f64() * 1000. / (b - a) as f64
                    );
                }
                println!(
                    "GI {rays} rays {:?} {:.3} ms",
                    gpu.extent(),
                    (t1 - t0).as_secs_f64() * 1000. / (n1 - n0) as f64
                );
            }
        }
        gpu.release()
    }

    fn check_ssr(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = courtyard()?;
        scene.instances.truncate(2);
        scene.instances[0].position = [0., -0.12, 0.];
        scene.instances[0].material = Material {
            albedo: [0.9; 3],
            roughness: 0.1,
            metallic: 1.,
            emission: 0.,
        };
        scene.instances[1].mesh = 1;
        scene.instances[1].position = [0., 3., -3.25];
        scene.instances[1].material = Material {
            albedo: [1., 0., 0.],
            roughness: 1.,
            metallic: 0.,
            emission: 3.,
        };
        scene.intensity = 0.;
        scene.shadows = false;
        let mut camera = view();
        camera.radius = 6.;
        camera.camera(&mut scene);
        let mut renderer = SceneRenderer::deferred_ssr(gpu, meshes, 2, DrawMode::Direct, None)?;
        renderer.set_ssao(2., 0.04, 0.)?;
        assert!(renderer.set_ssr(0., 0.2, 1.).is_err());
        renderer.set_ssr(30., 0.25, 0.)?;
        let ibl = sample(gpu, &mut renderer, &scene)?;
        renderer.set_ssr(30., 0.25, 1.)?;
        let reflected = sample(gpu, &mut renderer, &scene)?;
        scene.instances.pop();
        let fallback = sample(gpu, &mut renderer, &scene)?;
        println!("SSR {reflected:?}, IBL {ibl:?}, miss {fallback:?}");
        assert_eq!(fallback, ibl);
        assert!(reflected[0] > ibl[0].saturating_add(10) && reflected[2] < ibl[2]);
        gpu.release()
    }

    fn check_ssao(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = courtyard()?;
        scene.instances.truncate(2);
        scene.instances[0].position = [0., -0.12, 0.];
        scene.instances[1].mesh = 1;
        scene.instances[1].position = [0., 3., -1.55];
        scene.intensity = 0.;
        scene.shadows = false;
        let mut camera = view();
        camera.radius = 6.;
        camera.camera(&mut scene);
        let (mut renderer, choice) = SceneRenderer::with_quality(
            gpu,
            meshes,
            2,
            DrawMode::Direct,
            None,
            engine::GraphicsQuality::Medium,
        )?;
        assert_eq!(choice.selected, engine::GraphicsQuality::Medium);
        assert!(renderer.set_ssao(0., 0., 1.).is_err());
        renderer.set_ssao(2., 0.04, 0.)?;
        let baseline = sample(gpu, &mut renderer, &scene)?;
        renderer.set_ssao(2., 0.04, 3.)?;
        let shaded = sample(gpu, &mut renderer, &scene)?;
        scene.instances.pop();
        let flat = sample(gpu, &mut renderer, &scene)?;
        println!("SSAO disabled {baseline:?}, corner {shaded:?}, flat {flat:?}");
        assert_eq!(baseline, flat);
        assert!(shaded[0].saturating_add(2) < baseline[0]);
        gpu.release()
    }

    fn compare_paths(gpu: &mut VulkanBackend, meshes: &[&Mesh]) -> EngineResult<()> {
        let mut scene = courtyard()?;
        view().camera(&mut scene);
        scene.shadows = false;
        scene.instances.truncate(2);
        scene.instances[0].position = [0., 0., 0.];
        scene.instances[1].position = [0., 1., 3.];
        scene.instances[1].mesh = 1;
        scene.instances[1].material = Material {
            albedo: [0.9, 0.12, 0.04],
            metallic: 0.8,
            roughness: 0.25,
            emission: 0.4,
        };
        check_ssao(gpu, meshes)?;
        check_ssr(gpu, meshes)?;
        check_taa(gpu, meshes)?;
        check_motion_blur(gpu, meshes)?;
        check_depth_of_field(gpu, meshes)?;
        check_volumetric_lighting(gpu, meshes)?;
        check_gi(gpu, meshes)?;
        use engine::{LightAttenuation, LightComponent, PointLight};
        let point = |x| {
            LightComponent::point(PointLight::new(
                Vector3::new(x, 2., 5.),
                Vector3::ONE,
                4.,
                LightAttenuation::new(1., 0., 1.),
            ))
        };
        let lights = [
            LightComponent::directional(Vector3::Y, 1.),
            point(0.),
            point(10000.),
        ];
        let (mut classic, choice) = SceneRenderer::with_quality(
            gpu,
            meshes,
            2,
            DrawMode::Direct,
            None,
            engine::GraphicsQuality::Low,
        )?;
        assert_eq!(choice.selected, engine::GraphicsQuality::Low);
        classic.update_lit(gpu, &scene, &lights)?;
        let expected = gpu.submit_sample()?.unwrap();
        gpu.release()?;
        let mut tiled =
            SceneRenderer::forward_plus(gpu, meshes, 2, DrawMode::GpuDriven, None, 0.01)?;
        tiled.update_lit(gpu, &scene, &lights)?;
        let actual = gpu.submit_sample()?.unwrap();
        assert!(expected.iter().zip(actual).all(|(a, b)| a.abs_diff(b) <= 1));
        gpu.wait_for_submission()?;
        let mut bytes = vec![0; gpu.statistics().buffer_bytes];
        gpu.read_storage(&mut bytes)?;
        for mask in bytes[bytes.len() - 576 * 16..][..576 * 4]
            .as_chunks::<4>()
            .0
        {
            assert_eq!(u32::from_ne_bytes(*mask), 3);
        }
        let local = [
            lights[0],
            LightComponent::point(PointLight::new(
                Vector3::new(0., 2., 5.),
                Vector3::ONE,
                0.03,
                LightAttenuation::new(1., 0., 1.),
            )),
        ];
        tiled.update_lit(gpu, &scene, &local)?;
        gpu.submit_sample()?.unwrap();
        gpu.wait_for_submission()?;
        gpu.read_storage(&mut bytes)?;
        let masks = bytes[bytes.len() - 576 * 16..][..576 * 4]
            .as_chunks::<4>()
            .0;
        assert!(masks.contains(&1u32.to_ne_bytes()) && masks.contains(&3u32.to_ne_bytes()));
        tiled.set_screen_door_opacity(&[1., 0.5])?;
        tiled.update_lit(gpu, &scene, &lights)?;
        let partial = gpu.submit_sample()?.unwrap();
        tiled.set_screen_door_opacity(&[1., 0.])?;
        tiled.update_lit(gpu, &scene, &lights)?;
        let hidden = gpu.submit_sample()?.unwrap();
        assert_ne!(hidden, actual);
        assert!(partial == hidden || partial == actual);
        let object = scene.instances.pop().unwrap();
        tiled.update_lit(gpu, &scene, &lights)?;
        assert_eq!(hidden, gpu.submit_sample()?.unwrap());
        scene.instances.push(object);
        gpu.release()?;
        let mut clustered =
            SceneRenderer::clustered(gpu, meshes, 2, DrawMode::GpuDriven, None, 0.01)?;
        let mut dense = [point(10000.); 128];
        dense[0] = lights[0];
        dense[127] = lights[1];
        clustered.update_lit(gpu, &scene, &dense)?;
        let pixel = gpu.submit_sample()?.unwrap();
        assert!(expected.iter().zip(pixel).all(|(a, b)| a.abs_diff(b) <= 1));
        gpu.wait_for_submission()?;
        bytes.resize(gpu.statistics().buffer_bytes, 0);
        gpu.read_storage(&mut bytes)?;
        let last = &bytes[bytes.len() - 576 * 16 * 4..];
        let center = |z: usize| {
            let i = (z * 576 + 9 * 32 + 16) * 4;
            u32::from_ne_bytes(last[i..i + 4].try_into().unwrap())
        };
        assert_eq!(center(3), 1 << 31);
        assert_eq!(center(15), 0);
        for (i, light) in dense.iter_mut().enumerate() {
            *light = LightComponent::point(PointLight::new(
                Vector3::new((i % 16) as f32 * 0.25 - 2., 2. + (i / 16) as f32 * 0.25, 5.),
                Vector3::ONE,
                0.06,
                LightAttenuation::new(1., 0., 0.01),
            ));
        }
        clustered.update_lit(gpu, &scene, &dense)?;
        let full = gpu.submit_sample()?.unwrap();
        gpu.wait_for_submission()?;
        gpu.read_storage(&mut bytes)?;
        for word in bytes[bytes.len() - 576 * 16 * 16..]
            .as_chunks::<{ 576 * 16 * 4 }>()
            .0
        {
            let offset = (3 * 576 + 9 * 32 + 16) * 4;
            assert_eq!(&word[offset..offset + 4], &u32::MAX.to_ne_bytes());
        }
        gpu.release()?;
        let mut forward = SceneRenderer::from_meshes(gpu, meshes, 2, DrawMode::Direct, None)?;
        forward.update_lit(gpu, &scene, &dense)?;
        let baseline = gpu.submit_sample()?.unwrap();
        assert!(baseline.iter().zip(full).all(|(a, b)| a.abs_diff(b) <= 1));
        gpu.release()?;
        let mut reference = None;
        for mode in [DrawMode::Direct, DrawMode::Indirect, DrawMode::GpuDriven] {
            for deferred in [false, true] {
                let mut renderer = if deferred {
                    SceneRenderer::deferred(gpu, meshes, 2, mode, None)?
                } else {
                    SceneRenderer::from_meshes(gpu, meshes, 2, mode, None)?
                };
                let front = sample(gpu, &mut renderer, &scene)?;
                let mut decal = marking();
                decal.shape = engine::DecalShape::Ellipse;
                renderer.set_decals(&[decal])?;
                assert_eq!(front, sample(gpu, &mut renderer, &scene)?);
                renderer.set_decals(&[])?;
                scene.instances.reverse();
                assert_eq!(front, sample(gpu, &mut renderer, &scene)?);
                scene.instances.reverse();
                let object = scene.instances.pop().unwrap();
                let back = sample(gpu, &mut renderer, &scene)?;
                renderer.set_decals(&[decal])?;
                let painted = sample(gpu, &mut renderer, &scene)?;
                assert_ne!(painted, back);
                assert!(
                    renderer
                        .set_decals(&[decal; engine::MAX_DECALS + 1])
                        .is_err()
                );
                assert_eq!(sample(gpu, &mut renderer, &scene)?, painted);
                decal.center.y = 1.;
                renderer.set_decals(&[decal])?;
                assert_eq!(sample(gpu, &mut renderer, &scene)?, back);
                scene.instances.push(object);
                assert_ne!(front, back);
                let pixels = [front, back, painted];
                let expected = reference.get_or_insert(pixels);
                assert!(
                    pixels
                        .iter()
                        .flatten()
                        .zip(expected.iter().flatten())
                        .all(|(a, b)| a.abs_diff(*b) <= 1),
                    "{mode:?} deferred={deferred} {pixels:?} vs {expected:?}"
                );
                gpu.release()?;
            }
        }
        Ok(())
    }

    fn sample(
        gpu: &mut VulkanBackend,
        renderer: &mut SceneRenderer,
        scene: &Scene,
    ) -> EngineResult<[u8; 4]> {
        renderer.update(gpu, scene)?;
        gpu.submit_sample()?
            .ok_or_else(|| BackendError("Skipped cascade test frame".into()))
    }

    fn check(
        gpu: &mut VulkanBackend,
        renderer: &mut SceneRenderer,
        scene: &mut Scene,
        config: CascadeConfig,
    ) -> EngineResult<()> {
        gpu.wait_for_submission()?;
        #[cfg(test)]
        super::tests::check_inventory(gpu);
        super::export_graph(gpu, "f6").expect("F6 render graph");
        let mut data = vec![0; gpu.statistics().buffer_bytes];
        gpu.read_storage(&mut data)?;
        let bytes = SHADOW_RESOLUTION * SHADOW_RESOLUTION * 4;
        let maps = &data[data.len() - CASCADE_COUNT * bytes..];
        let mut counts = Vec::new();
        for map in maps.chunks_exact(bytes) {
            let count = map
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|&&b| f32::from_ne_bytes(b) < 1.)
                .count();
            assert!(count > 0);
            counts.push(count);
        }
        println!("Shadow map populated texels {counts:?}");
        if let Some(stats) = gpu.device().gpu_profiler_statistics() {
            assert!(stats.statistics("pass/CascadedShadows").is_some());
        }
        let mut camera = view();
        for distance in [6., 14., 30., 54., 85.] {
            camera.radius = distance;
            camera.camera(scene);
            scene.shadows = true;
            let dark = sample(gpu, renderer, scene)?;
            scene.shadows = false;
            let lit = sample(gpu, renderer, scene)?;
            println!("Depth {distance} shadow {dark:?} lit {lit:?}");
            if distance < config.max_distance {
                assert!(lit[0].saturating_sub(dark[0]) > 5);
                let columns = scene
                    .instances
                    .split_off(scene.instances.iter().position(|v| v.mesh != 0).unwrap());
                scene.shadows = true;
                let clear = sample(gpu, renderer, scene)?;
                scene.instances.extend(columns);
                println!("Ground without columns at {distance}: {clear:?}");
                assert!(clear[0].saturating_sub(dark[0]) > 50);
            } else {
                assert_eq!(dark, lit);
            }
        }
        scene.shadows = true;
        let levels =
            engine::shadow_cascades(&scene.camera, Vector3::from_array(scene.sun), config)?;
        for cascade in levels {
            camera.radius = cascade.far - 0.005;
            camera.camera(scene);
            let before = sample(gpu, renderer, scene)?;
            camera.radius = cascade.far + 0.005;
            camera.camera(scene);
            let after = sample(gpu, renderer, scene)?;
            assert!(
                before.iter().zip(after).all(|(&a, b)| a.abs_diff(b) < 8),
                "{before:?} {after:?}"
            );
        }
        camera.radius = (levels[3].blend_start + levels[3].far) * 0.5;
        camera.camera(scene);
        let blended = sample(gpu, renderer, scene)?;
        renderer.set_cascade_config(CascadeConfig {
            transition: 0.,
            ..config
        })?;
        let hard = sample(gpu, renderer, scene)?;
        scene.shadows = false;
        let lit = sample(gpu, renderer, scene)?;
        assert!(
            hard[0] < blended[0] && blended[0] < lit[0],
            "{hard:?} {blended:?} {lit:?}"
        );
        scene.shadows = true;
        camera.radius = 14.;
        camera.camera(scene);
        for filter_radius in [0, 1, 2] {
            renderer.set_cascade_config(CascadeConfig {
                filter_radius,
                ..config
            })?;
            let pixel = sample(gpu, renderer, scene)?;
            assert!(pixel[0] < lit[0]);
            renderer.set_cascade_config(CascadeConfig {
                filter_radius,
                visualize: true,
                ..config
            })?;
            assert_ne!(sample(gpu, renderer, scene)?, pixel);
        }
        println!("Verified cascade transitions, visualization and PCF filters");
        gpu.release()
    }
}
