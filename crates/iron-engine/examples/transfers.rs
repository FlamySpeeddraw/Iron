use engine::{
    Engine, EngineError, EngineResult, GpuBufferUploadKind, GpuQueue, GpuUploadBatch,
    GpuUploadHandle, GpuUploadRequest, GpuUploadUsage, RenderExternalResource,
    RenderExternalResources, RenderGpuExecutor, RenderGraph, RenderGraphCompiler,
    RenderPassDescriptor, RenderResourceDescriptor, ResourceBudget, Window, WindowConfig,
    WindowHandler,
};

const SAMPLE: &str = r#"#version 430 core
layout(local_size_x=1) in;
layout(binding=0) uniform sampler2D sourceTexture;
layout(std430,binding=0) buffer OutputData { uvec4 color; };
void main(){color=uvec4(round(texelFetch(sourceTexture,ivec2(0),2)*255.0));}
"#;

#[derive(Default)]
struct Transfers {
    handles: Vec<GpuUploadHandle>,
    frames: u32,
}

fn storage(size: usize, value: u8) -> GpuUploadRequest {
    GpuUploadRequest::buffer(
        GpuBufferUploadKind::ShaderStorage,
        GpuUploadUsage::Static,
        vec![value; size],
    )
}

impl WindowHandler for Transfers {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let stats = ctx
            .gpu_transfer_statistics()
            .ok_or(EngineError::InvalidGraphicsResource)?;
        let base = ctx.resource_statistics().estimated_gpu_bytes;
        assert!(base >= stats.staging_bytes);
        ctx.set_resource_budget(Some(ResourceBudget::new(base + 16)));
        assert!(
            ctx.submit_gpu_upload_batch([storage(16, 1), storage(16, 2)].into_iter().collect())
                .is_err()
        );
        assert_eq!(ctx.reserved_upload_bytes(), 0);
        ctx.set_resource_budget(None);
        let mut batch = GpuUploadBatch::new();
        batch
            .push(storage(16, 0))
            .push(GpuUploadRequest::texture_rgba8(
                4,
                4,
                [17, 89, 201, 255].repeat(16),
                true,
            ));
        for i in 1..=stats.slots * 2 {
            batch.push(storage(stats.slot_bytes, i as u8));
        }
        batch.push(storage(stats.slot_bytes + 4, 255));
        let bytes = batch.byte_count().unwrap();
        let semaphore = ctx.signal_gpu_semaphore()?;
        ctx.wait_gpu_semaphore(semaphore, GpuQueue::Transfer)?;
        assert!(
            ctx.wait_gpu_semaphore(semaphore, GpuQueue::Graphics)
                .is_err()
        );
        let unused = ctx.signal_gpu_semaphore()?;
        ctx.discard_gpu_semaphore(unused)?;
        assert!(ctx.discard_gpu_semaphore(unused).is_err());
        self.handles = ctx.submit_gpu_upload_batch(batch).map_err(|error| {
            eprintln!("{error}");
            EngineError::InvalidGraphicsResource
        })?;
        assert_eq!(ctx.reserved_upload_bytes(), bytes as u64 + 20);
        Ok(())
    }
    fn on_render(&mut self, window: &mut Window, _dt: f32) -> EngineResult<()> {
        self.frames += 1;
        assert!(self.frames < 600, "Transfer timeout");
        if !self.handles.iter().all(GpuUploadHandle::is_finished) {
            return Ok(());
        }
        let mut ctx = window.render_context();
        let stats = ctx.gpu_transfer_statistics().unwrap();
        assert_eq!(ctx.reserved_upload_bytes(), 0);
        assert_eq!(stats.completed_groups, stats.submitted_groups);
        assert_eq!(stats.submitted_groups, 2 * stats.slots as u64 + 2);
        assert_eq!(stats.direct_commands, 1);
        assert_eq!(stats.queue_waits, 1);
        assert_eq!(stats.staged_commands, self.handles.len() as u64 - 1);
        assert!(stats.slot_reuses >= stats.slots as u64);
        let mut resources = self
            .handles
            .drain(..)
            .map(|h| h.resource().unwrap().unwrap());
        let output = resources.next().unwrap().shader_storage_buffer().unwrap();
        let texture = resources.next().unwrap().texture().unwrap();
        let compute = ctx.create_compute_shader(SAMPLE)?;
        let mut graph = RenderGraph::new();
        let buffer = graph
            .add_resource(
                "Sample",
                RenderResourceDescriptor::shader_storage_buffer(16).external(),
            )
            .unwrap();
        let image = graph
            .add_resource(
                "Source mip",
                RenderResourceDescriptor::texture(
                    engine::RenderResourceSize::absolute(4, 4),
                    ctx.texture_format(texture)?,
                )
                .external(),
            )
            .unwrap();
        let sample = graph
            .add_pass(
                RenderPassDescriptor::compute("Sample mip")
                    .read(image)
                    .write(buffer),
            )
            .unwrap();
        graph
            .add_pass(RenderPassDescriptor::transfer("Read pixels").read(buffer))
            .unwrap();
        let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();
        let mut external = RenderExternalResources::new();
        external
            .bind(
                &graph,
                buffer,
                RenderExternalResource::ShaderStorageBuffer(output),
            )
            .unwrap();
        external
            .bind(&graph, image, RenderExternalResource::Texture(texture))
            .unwrap();
        let mut executor = RenderGpuExecutor::new();
        let mut pixels = [0; 16];
        executor
            .execute(
                &mut ctx,
                &graph,
                &compiled,
                &external,
                |ctx, pass, resources| {
                    let id = resources.shader_storage_buffer(buffer)?;
                    if pass.id() == sample {
                        ctx.bind_shader_storage_buffer(id, 0)?;
                        ctx.bind_texture(resources.texture(image)?, 0)?;
                        ctx.dispatch_compute(compute, 1, 1, 1)?;
                    } else {
                        ctx.read_shader_storage_buffer(id, 0, &mut pixels)?;
                    }
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(executor.executor().executed_passes(), 2);
        executor.destroy(&mut ctx).unwrap();
        let point = ctx.signal_gpu_fence()?;
        if ctx.poll_gpu_fence(point)?.is_pending() {
            assert!(ctx.wait_gpu_fence(point, 1_000_000_000)?.is_signaled());
        }
        assert!(ctx.poll_gpu_fence(point)?.is_signaled());
        println!(
            "Verified graphics-to-transfer wait, compute-to-readback barrier and fence {}",
            point.submission()
        );
        assert_eq!(
            pixels,
            [17u32, 89, 201, 255].map(u32::to_ne_bytes).as_flattened()
        );
        ctx.delete_compute_shader(compute)?;
        ctx.delete_texture(texture)?;
        ctx.delete_shader_storage_buffer(output)?;
        let mut data = vec![0; stats.slot_bytes + 4];
        for (index, resource) in resources.enumerate() {
            let id = resource.shader_storage_buffer().unwrap();
            let (size, value) = if index == stats.slots * 2 {
                (stats.slot_bytes + 4, 255)
            } else {
                (stats.slot_bytes, (index + 1) as u8)
            };
            ctx.read_shader_storage_buffer(id, 0, &mut data[..size])?;
            assert!(data[..size].iter().all(|&b| b == value));
            ctx.delete_shader_storage_buffer(id)?;
        }
        assert_eq!(ctx.resource_statistics().live_resources, 0);
        println!("Verified texture mip and buffer contents. {stats:?}");
        window.close();
        Ok(())
    }
}
fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Asynchronous transfers".into(),
            asynchronous_uploads: true,
            ..Default::default()
        },
        Transfers::default(),
    )?;
    engine.run(|_| {})
}
