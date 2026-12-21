use engine::{
    AllocationStrategy, BufferUsage, Engine, EngineError, EngineResult, FullscreenTriangle,
    GpuAllocationId, GpuHeapDescriptor, GpuHeapId, GpuHeapKind, GpuMemoryType, GpuUploadHandle,
    GpuUploadUsage, Key, ResourceBudget, ShaderId, Window, WindowConfig, WindowHandler,
};

const COMPUTE: &str = r#"#version 430 core
layout(local_size_x=1) in;
layout(std140,binding=5) uniform Params { vec4 tint; };
layout(std430,binding=0) buffer Palette { vec4 result; };
void main() { result = tint * 0.5; }
"#;

const FRAGMENT: &str = r#"#version 430 core
in vec2 vTexCoord;
out vec4 color;
uniform float time;
layout(std140) uniform Params { vec4 tint; };
layout(std430,binding=0) readonly buffer Palette { vec4 result; };
void main() {
    vec2 p = vTexCoord - 0.5;
    float wave = 0.5 + 0.5*cos(42.0*length(p) - time*3.0 + 2.0*sin(6.0*p.x + time));
    vec3 surface = mix(result.rgb, tint.rgb, wave);
    color = vec4(surface * (0.25 + 0.75*pow(wave, 3.0)), 1.0);
}
"#;

#[derive(Default)]
struct MemoryDemo {
    heaps: Vec<GpuHeapId>,
    ranges: Vec<(GpuAllocationId, GpuAllocationId)>,
    shader: Option<ShaderId>,
    triangle: Option<FullscreenTriangle>,
    pending: Option<GpuUploadHandle>,
    frames: u32,
    time: f32,
    verify: bool,
}

fn bytes(color: [f32; 4]) -> [u8; 16] {
    color
        .map(f32::to_ne_bytes)
        .as_flattened()
        .try_into()
        .unwrap()
}

fn upload_error(error: engine::SharedContextError) -> EngineError {
    eprintln!("{error}");
    EngineError::InvalidGraphicsResource
}

impl WindowHandler for MemoryDemo {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let triangle = FullscreenTriangle::new(&mut ctx)?;
        let shader = ctx.create_shader(
            include_str!("../assets/shaders/post_processing/fullscreen.vert.glsl"),
            FRAGMENT,
        )?;
        ctx.bind_uniform_block(shader, "Params", 5)?;
        self.shader = Some(shader);
        let compute = ctx.create_compute_shader(COMPUTE)?;
        let caps = ctx.capabilities();
        let size = 4096.max(
            caps.uniform_buffer_offset_alignment
                .max(caps.shader_storage_buffer_offset_alignment)
                * 4,
        );
        println!(
            "Offset alignment: UBO {} B, SSBO {} B",
            caps.uniform_buffer_offset_alignment, caps.shader_storage_buffer_offset_alignment
        );
        let initial = ctx.resource_statistics().estimated_gpu_bytes;
        let descriptor = GpuHeapDescriptor {
            kind: GpuHeapKind::UniformBuffer,
            size,
            memory_type: GpuMemoryType::Upload,
            strategy: AllocationStrategy::FirstFit,
        };
        let uniforms = ctx.create_gpu_heap(descriptor)?;
        self.heaps.push(uniforms);
        let storage = ctx.create_gpu_heap(GpuHeapDescriptor {
            kind: GpuHeapKind::StorageBuffer,
            memory_type: if self.verify {
                GpuMemoryType::Readback
            } else {
                GpuMemoryType::DevicePreferred
            },
            strategy: AllocationStrategy::BestFit,
            ..descriptor
        })?;
        self.heaps.push(storage);
        for tint in [[1.0, 0.25, 0.0625, 1.0], [0.0625, 0.5, 1.0, 1.0]] {
            let input = ctx.allocate_gpu_memory(uniforms, 16, 16)?;
            let output = ctx.allocate_gpu_memory(storage, 16, 16)?;
            self.ranges.push((input, output));
            ctx.write_gpu_memory(input, 0, &bytes(tint))?;
            ctx.bind_gpu_allocation(input, 5)?;
            ctx.bind_gpu_allocation(output, 0)?;
            ctx.dispatch_compute(compute, 1, 1, 1)?;
        }
        ctx.shader_storage_barrier()?;
        ctx.delete_compute_shader(compute)?;
        if self.verify {
            ctx.buffer_update_barrier()?;
            for (i, &(input, output)) in self.ranges.iter().enumerate() {
                let mut actual = [0; 16];
                let tint = if i == 0 {
                    [1.0, 0.25, 0.0625, 1.0]
                } else {
                    [0.0625, 0.5, 1.0, 1.0]
                };
                ctx.read_gpu_memory(input, 0, &mut actual)?;
                assert_eq!(actual, bytes(tint));
                ctx.read_gpu_memory(output, 0, &mut actual)?;
                assert_eq!(actual, bytes(tint.map(|v| v * 0.5)));
                assert!(ctx.write_gpu_memory(input, 15, &[0, 0]).is_err());
                assert!(
                    ctx.read_gpu_memory(output, usize::MAX, &mut actual)
                        .is_err()
                );
                for range in [input, output] {
                    let info = ctx.gpu_allocation_info(range)?;
                    assert_eq!(info.offset % info.alignment, 0);
                    assert_eq!(info.offset == 0, i == 0);
                }
            }
            assert!(matches!(
                ctx.delete_gpu_heap(uniforms),
                Err(EngineError::ResourceInUse)
            ));
            let small = ctx.allocate_gpu_memory(uniforms, 4, 4)?;
            ctx.bind_gpu_allocation(small, 5)?;
            assert!(matches!(
                triangle.draw(&mut ctx, shader),
                Err(EngineError::UniformBufferTooSmall { .. })
            ));
            ctx.free_gpu_memory(small)?;
            assert!(matches!(
                triangle.draw(&mut ctx, shader),
                Err(EngineError::UniformBindingNotFound { .. })
            ));
            let replacement = ctx.allocate_gpu_memory(uniforms, 4, 4)?;
            assert_ne!(replacement, small);
            assert!(ctx.free_gpu_memory(small).is_err());
            ctx.free_gpu_memory(replacement)?;
            let used = ctx.resource_statistics().estimated_gpu_bytes;
            assert_eq!(used, initial + 2 * size as u64);
            let config = engine::TextureConfig {
                generate_mipmaps: true,
                ..Default::default()
            };
            ctx.set_resource_budget(Some(ResourceBudget::new(used + 83)));
            assert!(matches!(
                ctx.create_texture_2d(4, 4, engine::TextureFormat::Rgba8, &[0; 64], config),
                Err(EngineError::ResourceBudgetExceeded(_))
            ));
            ctx.set_resource_budget(Some(ResourceBudget::new(used + 84)));
            let texture =
                ctx.create_texture_2d(4, 4, engine::TextureFormat::Rgba8, &[0; 64], config)?;
            assert_eq!(ctx.resource_statistics().estimated_gpu_bytes, used + 84);
            ctx.delete_texture(texture)?;
            assert!(matches!(
                ctx.create_empty_cubemap(4, engine::TextureFormat::Rgba8, config),
                Err(EngineError::ResourceBudgetExceeded(_))
            ));
            assert!(matches!(
                ctx.create_renderbuffer(4, 4, engine::RenderbufferFormat::Depth32FStencil8),
                Err(EngineError::ResourceBudgetExceeded(_))
            ));
            ctx.set_resource_budget(Some(ResourceBudget::new(used + 64)));
            assert!(matches!(
                ctx.create_gpu_heap(descriptor),
                Err(EngineError::ResourceBudgetExceeded(_))
            ));
            let handle = ctx
                .upload_uniform_buffer_async(vec![0; 64], GpuUploadUsage::Dynamic)
                .map_err(upload_error)?;
            assert_eq!(ctx.reserved_upload_bytes(), 64);
            assert!(
                ctx.upload_uniform_buffer_async(vec![0; 16], GpuUploadUsage::Dynamic)
                    .is_err()
            );
            assert!(matches!(
                ctx.create_shader_storage_buffer(16, BufferUsage::Dynamic),
                Err(EngineError::ResourceBudgetExceeded(_))
            ));
            assert!(matches!(
                FullscreenTriangle::new(&mut ctx),
                Err(EngineError::ResourceBudgetExceeded(_))
            ));
            self.pending = Some(handle);
        }
        self.triangle = Some(triangle);
        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, dt: f32) -> EngineResult<()> {
        if (!self.verify && window.input().is_key_pressed(Key::Escape))
            || (self.verify && self.frames >= 60 && self.pending.is_none())
        {
            window.close();
            return Ok(());
        }
        let mut ctx = window.render_context();
        if let Some(handle) = &self.pending {
            assert!(self.frames < 600, "Timed out waiting for shared upload");
            if let Some(buffer) = ctx
                .poll_uniform_buffer_upload(handle)
                .map_err(upload_error)?
            {
                assert_eq!(ctx.reserved_upload_bytes(), 0);
                ctx.validate_resource_allocation(0).unwrap();
                ctx.defer_delete_uniform_buffer(buffer)?;
                assert!(ctx.validate_resource_allocation(1).is_err());
                ctx.finish_deferred_resources();
                ctx.validate_resource_allocation(64).unwrap();
                self.pending = None;
                println!("Verified async reservations and deferred release");
            }
        }
        let shader = self.shader.ok_or(EngineError::InvalidGraphicsResource)?;
        let triangle = self
            .triangle
            .as_ref()
            .ok_or(EngineError::InvalidGraphicsResource)?;
        self.time += dt;
        ctx.set_uniform_float(shader, "time", self.time)?;
        let (width, height) = ctx.framebuffer_size();
        if width < 2 || height < 1 {
            return Ok(());
        }
        for (i, &(input, output)) in self.ranges.iter().enumerate() {
            let x = i as i32 * width / 2;
            ctx.set_viewport(x, 0, if i == 0 { width / 2 } else { width - x }, height)?;
            ctx.bind_gpu_allocation(input, 5)?;
            ctx.bind_gpu_allocation(output, 0)?;
            triangle.draw(&mut ctx, shader)?;
        }
        ctx.reset_viewport()?;
        self.frames += 1;
        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();
        for (input, output) in self.ranges.drain(..) {
            for id in [input, output] {
                if let Err(error) = ctx.free_gpu_memory(id) {
                    eprintln!("{error}");
                }
            }
        }
        for heap in self.heaps.drain(..) {
            if self.verify {
                let stats = ctx.gpu_heap_statistics(heap).unwrap();
                assert_eq!(stats.largest_free_block, stats.capacity);
                assert_eq!(stats.fragmentation(), 0.0);
            }
            if let Err(error) = ctx.delete_gpu_heap(heap) {
                eprintln!("{error}");
            }
        }
        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("{error}");
        }
        if let Some(mut triangle) = self.triangle.take()
            && let Err(error) = triangle.destroy(&mut ctx)
        {
            eprintln!("{error}");
        }
        if self.verify {
            assert_eq!(ctx.resource_statistics().live_resources, 0);
            println!("Verified UBO and SSBO ranges over {} frames", self.frames);
        }
    }
}

fn main() -> EngineResult<()> {
    let verify = std::env::args().any(|arg| arg == "--verify");
    let mut engine = Engine::new()?;
    engine.create_window(
        WindowConfig {
            title: "Iron Engine - GPU memory heaps".into(),
            asynchronous_uploads: verify,
            ..Default::default()
        },
        MemoryDemo {
            verify,
            ..Default::default()
        },
    )?;
    engine.run(|_| {})
}
