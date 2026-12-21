use engine::{
    Bloom, BloomConfig, Engine, EngineError, EngineResult, GraphicsDevice, HdrConfig, HdrPipeline,
    HdrRenderGraph, Key, Matrix4, MeshId, ProfilerConfig, RenderContext, ShaderId, ShadowMap,
    ShadowMapConfig, VSync, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX: &str = r#"
#version 430 core
layout(location = 0) in vec3 position;
out vec2 uv;
void main() {
    float side = gl_InstanceID == 0 ? 1.0 : -1.0;
    uv = vec2(position.x, (position.y + side) * 0.5);
    gl_Position = vec4(uv, 0.0, 1.0);
}
"#;

const FRAGMENT: &str = r#"
#version 430 core
in vec2 uv;
uniform float time;
out vec4 color;
void main() {
    float h = abs(uv.y);
    float x = 1.6 * uv.x;
    if (uv.y < 0.0) {
        for (int i = 1; i <= 12; ++i) {
            float k = float(i);
            x += 0.045 * sin(60.0 * k * h + time * k + x * 8.0) / k;
        }
    }
    float d = length(vec2(x, h - 0.32));
    vec3 sky = mix(vec3(1.0, 0.095, 0.045), vec3(0.005, 0.002, 0.06), smoothstep(0.0, 0.95, h));
    sky += vec3(7.0, 2.4, 0.32) * (1.0 - smoothstep(0.235, 0.239, d));
    float ridge = 0.1 + 0.07 * sin(6.0*x + time*0.3) + 0.045 * sin(14.0*x);
    if (h < ridge) sky = vec3(0.017, 0.004, 0.038);
    if (uv.y < 0.0) sky *= vec3(0.45, 0.6, 1.0) * (0.7 + 0.3*sin(220.0*h + time));
    color = vec4(sky, 1.0);
}
"#;

#[derive(Default)]
struct Demo {
    mesh: Option<MeshId>,
    shader: Option<ShaderId>,
    graph: Option<HdrRenderGraph>,
    elapsed: f32,
    next_report: f32,
    frames: u64,
    verify: bool,
    disabled: bool,
}

fn graphics_error(error: impl std::fmt::Display) -> EngineError {
    eprintln!("{error}");
    EngineError::InvalidGraphicsResource
}

fn report(device: GraphicsDevice<'_>) {
    let Some(s) = device.performance_snapshot() else {
        return;
    };
    let history = device.performance_history();
    let stats = history.statistics();
    let p95 = history.percentile_frame_time(95.0).unwrap_or_default();
    println!(
        "{} frames | {:.1} FPS | p95 {:.3} ms | CPU {:.3} ms | GPU {:.3} ms ({} samples) | present {:.3} ms",
        stats.frame_count(),
        stats.average_fps(),
        p95.as_secs_f64() * 1000.0,
        stats.cpu_time().average_milliseconds(),
        stats.gpu_time().average_milliseconds(),
        stats.gpu_time().sample_count(),
        stats.presentation_time().average_milliseconds()
    );
    println!(
        "{} draws | {} triangles | {} shader, {} texture, {} state changes | {:.2} MiB estimated | {} pool reuses",
        s.drawing.draw_calls(),
        s.drawing.submitted_triangles(),
        s.drawing.shader_changes(),
        s.drawing.texture_changes(),
        s.drawing.render_state_changes(),
        s.resources.memory.estimated_gpu_bytes as f64 / 1048576.0,
        s.resources.pool_reuses
    );
    if let Some(gpu) = device.gpu_profiler_statistics() {
        println!(
            "GPU samples resolved {} | dropped {}",
            gpu.resolved_samples(),
            gpu.dropped_samples()
        );
        if let Some((name, timing)) = gpu.most_expensive_pass() {
            println!(
                "Highest GPU mean: {name} ({:.3} ms)",
                timing.average_milliseconds()
            );
        }
        let mut passes: Vec<_> = gpu
            .sections()
            .filter(|(name, _)| *name != "frame")
            .collect();
        passes.sort_by_key(|(_, s)| std::cmp::Reverse(s.average_duration()));
        for (name, timing) in passes {
            print!("  {name}: GPU {:.4} ms", timing.average_milliseconds());
            if let Some(cpu) = device
                .cpu_profiler()
                .statistics(&format!("render_frame/on_render/{name}"))
            {
                print!(" | CPU {:.4} ms", cpu.average_milliseconds());
            }
            println!();
        }
    }
}

fn verify_passes(ctx: &mut RenderContext<'_>, mesh: MeshId, shader: ShaderId) -> EngineResult<()> {
    let mut scene = engine::Scene::new();
    let camera = scene.create_entity("Camera");
    scene.set_camera(camera, engine::Camera::default())?;
    scene.render(ctx)?;
    let mut graph = engine::SceneRenderGraph::new().map_err(graphics_error)?;
    scene
        .render_with_graph(ctx, &mut graph)
        .map_err(graphics_error)?;
    graph.destroy(ctx).map_err(graphics_error)?;
    scene.destroy_render_queue(ctx)?;
    let failure = ctx.profile_render_pass("error path", |_| {
        Err::<(), _>(EngineError::InvalidGraphicsResource)
    });
    assert!(failure.is_err());
    let mut shadow = ShadowMap::new(ctx, ShadowMapConfig::new(256))?;
    shadow.render(ctx, |ctx, map| map.draw_mesh(ctx, mesh, Matrix4::default()))?;
    shadow.destroy(ctx)?;
    let (w, h) = ctx.framebuffer_size();
    let mut hdr = HdrPipeline::new(ctx, w as u32, h as u32)?;
    let mut bloom = Bloom::new(ctx, w as u32, h as u32)?;
    hdr.render_with_bloom(ctx, &mut bloom, |ctx| {
        ctx.draw_mesh_instances(mesh, shader, 2)
    })?;
    bloom.destroy(ctx)?;
    hdr.destroy(ctx)?;
    let compute = ctx.create_compute_shader(
        r#"
#version 430 core
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer OutputValues { float values[]; };
void main() {
    uint i = gl_GlobalInvocationID.x + gl_NumWorkGroups.x * gl_GlobalInvocationID.y;
    values[i] *= 2.0;
}
"#,
    )?;
    let buffer = ctx.create_shader_storage_buffer(24, engine::BufferUsage::Dynamic)?;
    ctx.bind_shader_storage_buffer(buffer, 0)?;
    let mut values = [1., 2., 3., 4., 5., 6.];
    ctx.update_shader_storage_buffer_f32(buffer, 0, &values)?;
    ctx.profile_render_pass("compute", |ctx| ctx.dispatch_compute(compute, 2, 3, 1))?;
    ctx.buffer_update_barrier()?;
    ctx.read_shader_storage_buffer_f32(buffer, 0, &mut values)?;
    assert_eq!(values, [2., 4., 6., 8., 10., 12.]);
    ctx.delete_shader_storage_buffer(buffer)?;
    ctx.delete_compute_shader(compute)
}

impl Demo {
    fn check(&self, device: GraphicsDevice<'_>) {
        assert_eq!(device.profiling_enabled(), !self.disabled);
        let history = device.performance_history();
        if self.disabled {
            assert!(device.performance_snapshot().is_none());
            assert!(history.is_empty());
            assert!(device.gpu_profiler_statistics().is_none());
            assert_eq!(device.cpu_profiler().section_count(), 0);
            return;
        }
        let s = device.performance_snapshot().unwrap();
        assert_eq!(s.frame.frame_index, self.frames - 1);
        assert_eq!(s.drawing.instanced_draw_calls(), 1);
        assert_eq!(s.drawing.submitted_triangles(), s.drawing.draw_calls() + 3);
        assert!(s.drawing.texture_changes() > 0 && s.drawing.shader_changes() > 0);
        assert!(s.resources.pool_reuses > 0 && s.resources.memory.estimated_gpu_bytes > 0);
        assert_eq!(s.resources.total_uploaded_bytes(), 0);
        let stats = history.statistics();
        assert_eq!(stats.presentation_time().sample_count(), self.frames);
        assert_eq!(stats.frame_time().sample_count(), self.frames - 1);
        assert!(stats.gpu_time().sample_count() > 0);
        let gpu = device.gpu_profiler_statistics().unwrap();
        assert_eq!(gpu.dropped_samples(), 0);
        for name in self
            .graph
            .as_ref()
            .unwrap()
            .graph()
            .passes()
            .map(|pass| pass.name())
            .chain([
                "scene.camera",
                "scene.lighting",
                "scene.skybox",
                "Shadow Pass",
                "Camera Pass",
                "Lighting Pass",
                "Skybox Pass",
                "shadow.mapping",
                "hdr.scene",
                "hdr.present",
                "bloom.extract",
                "bloom.blur",
                "bloom.compose",
                "error path",
                "compute",
            ])
        {
            assert!(gpu.statistics(name).is_some(), "Missing GPU pass {name}");
            let key = format!("render_frame/on_render/{name}");
            assert!(
                device.cpu_profiler().statistics(&key).is_some(),
                "Missing CPU pass {key}"
            );
        }
        for sample in history.gpu_samples().filter(|s| s.name.as_ref() == "frame") {
            let frame = history
                .samples()
                .find(|frame| frame.frame_index == sample.frame_index)
                .unwrap();
            assert_eq!(frame.gpu_time, Some(sample.duration));
        }
        report(device);
    }
}

impl WindowHandler for Demo {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        ctx.configure_profiler(ProfilerConfig {
            enabled: !self.disabled,
            ..Default::default()
        })
        .map_err(graphics_error)?;
        self.mesh = Some(ctx.create_mesh(
            &[-1., -1., 0., 1., -1., 0., 1., 1., 0., -1., 1., 0.],
            &[0, 1, 2, 2, 3, 0],
            &VertexLayout {
                stride: 12,
                attributes: vec![VertexAttribute {
                    location: 0,
                    components: 3,
                    offset: 0,
                }],
            },
        )?);
        self.shader = Some(ctx.create_shader(VERTEX, FRAGMENT)?);
        self.graph = Some(
            HdrRenderGraph::new(
                &mut ctx,
                HdrConfig::default(),
                BloomConfig::default().with_iterations(2),
            )
            .map_err(graphics_error)?,
        );
        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, dt: f32) -> EngineResult<()> {
        if !self.verify && window.input().is_key_pressed(Key::Escape) {
            window.close();
            return Ok(());
        }
        self.elapsed += dt;
        let mut ctx = window.render_context();
        if self.verify && self.frames == 180 {
            self.check(ctx.device());
            window.close();
            return Ok(());
        }
        if !self.verify && self.elapsed >= self.next_report {
            report(ctx.device());
            self.next_report = self.elapsed + 1.0;
        }
        let mesh = self.mesh.ok_or(EngineError::InvalidGraphicsResource)?;
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        if self.verify && !self.disabled {
            if self.frames == 0 {
                verify_passes(&mut ctx, mesh, shader)?;
            } else if self.frames == 1 {
                let s = ctx.performance_snapshot().unwrap();
                assert_eq!(s.resources.readback_bytes, 24);
                assert_eq!(s.drawing.compute_dispatches(), 1);
                assert_eq!(s.drawing.compute_workgroups(), 6);
                assert!(s.drawing.render_state_changes() > 0);
                assert!(s.resources.pool_allocations > 0);
            }
        }
        self.graph
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?
            .render(&mut ctx, |ctx| {
                ctx.bind_shader(shader)?;
                ctx.set_uniform_float(shader, "time", self.elapsed)?;
                ctx.draw_mesh_instances(mesh, shader, 2)
            })
            .map_err(graphics_error)?;
        self.frames += 1;
        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();
        if let Some(mut graph) = self.graph.take()
            && let Err(error) = graph.destroy(&mut ctx)
        {
            eprintln!("{error}");
        }
        if let Some(mesh) = self.mesh.take()
            && let Err(error) = ctx.delete_mesh(mesh)
        {
            eprintln!("{error}");
        }
        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("{error}");
        }
        if self.verify {
            let remaining = ctx.resource_statistics();
            let cameras = usize::from(!self.disabled);
            assert_eq!(remaining.live_resources, cameras);
            assert_eq!(
                remaining.estimated_gpu_bytes,
                (cameras * engine::CameraUniformData::SIZE) as u64
            );
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - HDR sunset profiler".into(),
            vsync: VSync::Disabled,
            ..Default::default()
        },
        Demo {
            verify: std::env::args().any(|arg| arg == "--verify"),
            ..Default::default()
        },
    )?;

    engine.run(|_| {})
}
