use std::time::Instant;

use engine::{
    Engine, EngineError, EngineResult, GpuUploadHandle, GpuUploadStatus, GpuUploadUsage,
    GpuUploadedResource, Key, MeshId, RenderContext, ShaderId, SharedContextError, TextureId,
    VSync, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const VERTEX_SHADER: &str = r#"
#version 430 core

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec2 aTexCoord;

out vec2 vTexCoord;

void main() {
    vTexCoord = aTexCoord;
    gl_Position = vec4(aPosition, 1.0);
}
"#;

const FRAGMENT_SHADER: &str = r#"
#version 430 core

in vec2 vTexCoord;

uniform sampler2D uTexture;

out vec4 FragColor;

void main() {
    FragColor = texture(uTexture, vTexCoord);
}
"#;

struct PendingUpload {
    name: String,
    handle: GpuUploadHandle,
    started_at: Instant,
    last_status: GpuUploadStatus,
}

impl PendingUpload {
    fn new(name: impl Into<String>, handle: GpuUploadHandle) -> Self {
        Self {
            name: name.into(),
            handle,
            started_at: Instant::now(),
            last_status: GpuUploadStatus::Pending,
        }
    }
}

#[derive(Default)]
struct Sandbox {
    mesh: Option<MeshId>,
    shader: Option<ShaderId>,
    texture: Option<TextureId>,
    uploads: Vec<PendingUpload>,
    resources: Vec<GpuUploadedResource>,
}

impl Sandbox {
    fn upload_error(error: SharedContextError) -> EngineError {
        eprintln!("[GPU Upload] {error}");

        EngineError::InvalidGraphicsResource
    }

    fn create_geometry(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let vertices: [f32; 20] = [
            -1.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, -1.0,
            1.0, 0.0, 0.0, 1.0,
        ];

        let indices: [u32; 6] = [0, 1, 2, 2, 3, 0];

        let layout = VertexLayout {
            stride: 20,
            attributes: vec![
                VertexAttribute {
                    location: 0,
                    components: 3,
                    offset: 0,
                },
                VertexAttribute {
                    location: 1,
                    components: 2,
                    offset: 12,
                },
            ],
        };

        self.mesh = Some(ctx.create_mesh(&vertices, &indices, &layout)?);

        self.shader = Some(ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?);

        Ok(())
    }

    fn checkerboard(width: u32, height: u32) -> Vec<u8> {
        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);

        let tile_size = (width / 16).max(1);

        for y in 0..height {
            for x in 0..width {
                let checker = (x / tile_size + y / tile_size).is_multiple_of(2);

                let color = if checker {
                    [56, 189, 248, 255]
                } else {
                    [25, 45, 73, 255]
                };

                pixels.extend_from_slice(&color);
            }
        }

        pixels
    }

    fn submit_texture(&mut self, ctx: &mut RenderContext<'_>, size: u32) -> EngineResult<()> {
        let pixels = Self::checkerboard(size, size);

        let handle = ctx
            .upload_texture_async(size, size, pixels, true)
            .map_err(Self::upload_error)?;

        println!(
            "[Submitted] Texture {}x{} | Upload {}",
            size,
            size,
            handle.id().value(),
        );

        self.uploads
            .push(PendingUpload::new(format!("Texture {size}x{size}"), handle));

        Ok(())
    }

    fn submit_vertex_buffer(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let data = vec![1.0f32; 1_048_576];

        let handle = ctx
            .upload_vertex_buffer_async(data, GpuUploadUsage::Static)
            .map_err(Self::upload_error)?;

        println!("[Submitted] Vertex Buffer | Upload {}", handle.id().value(),);

        self.uploads
            .push(PendingUpload::new("Vertex Buffer", handle));

        Ok(())
    }

    fn submit_uniform_buffer(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let data = vec![0u8; 1024];

        let handle = ctx
            .upload_uniform_buffer_async(data, GpuUploadUsage::Dynamic)
            .map_err(Self::upload_error)?;

        println!(
            "[Submitted] Uniform Buffer | Upload {}",
            handle.id().value(),
        );

        self.uploads
            .push(PendingUpload::new("Uniform Buffer", handle));

        Ok(())
    }

    fn submit_shader_storage_buffer(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let data = vec![42u8; 4 * 1024 * 1024];

        let handle = ctx
            .upload_shader_storage_buffer_async(data, GpuUploadUsage::Dynamic)
            .map_err(Self::upload_error)?;

        println!(
            "[Submitted] Shader Storage Buffer | Upload {}",
            handle.id().value(),
        );

        self.uploads
            .push(PendingUpload::new("Shader Storage Buffer", handle));

        Ok(())
    }

    fn cancel_uploads(&self) {
        let mut cancelled = 0;

        for upload in &self.uploads {
            if upload.handle.cancel() {
                cancelled += 1;
            }
        }

        println!("[GPU Upload] Cancelled {cancelled} requests",);
    }

    fn collect_uploads(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        ctx.collect_gpu_uploads();

        let mut completed = Vec::new();

        self.uploads.retain_mut(|upload| {
            let status = upload.handle.status();

            if status != upload.last_status {
                println!("[Status] {}: {:?}", upload.name, status,);

                upload.last_status = status;
            }

            if !status.is_finished() {
                return true;
            }

            let elapsed = upload.started_at.elapsed().as_secs_f64() * 1000.0;

            match upload.handle.result() {
                Some(Ok(result)) => {
                    let mib = result.uploaded_bytes as f64 / (1024.0 * 1024.0);

                    println!(
                        "[Ready] {} | {:.3} MiB | {:.3} ms",
                        upload.name, mib, elapsed,
                    );

                    if let Some(resource) = result.resource {
                        completed.push(resource);
                    }
                }

                Some(Err(error)) => {
                    eprintln!("[Failed] {}: {}", upload.name, error,);
                }

                None => {
                    eprintln!("[GPU Upload] Missing result: {}", upload.name,);
                }
            }

            false
        });

        for resource in completed {
            match resource {
                GpuUploadedResource::Texture(texture) => {
                    let previous = self.texture.replace(texture);

                    if let Some(previous) = previous {
                        ctx.delete_texture(previous)?;
                    }

                    println!("[Texture] Active: {texture:?}",);
                }

                _ => {
                    println!("[Resource] Registered: {resource:?}",);

                    self.resources.push(resource);
                }
            }
        }

        Ok(())
    }

    fn destroy_resource(
        ctx: &mut RenderContext<'_>,
        resource: GpuUploadedResource,
    ) -> EngineResult<()> {
        match resource {
            GpuUploadedResource::Texture(id) => ctx.delete_texture(id),

            GpuUploadedResource::VertexBuffer(id) => ctx.delete_vertex_buffer(id),

            GpuUploadedResource::UniformBuffer(id) => ctx.delete_uniform_buffer(id),

            GpuUploadedResource::ShaderStorageBuffer(id) => ctx.delete_shader_storage_buffer(id),
        }
    }
}

impl WindowHandler for Sandbox {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        let mut ctx = window.render_context();

        ctx.configure_profiler(engine::ProfilerConfig {
            enabled: true,
            ..Default::default()
        })
        .map_err(|error| {
            eprintln!("[Profiler] {error}");
            EngineError::InvalidGraphicsResource
        })?;

        println!();
        println!("========= ASYNCHRONOUS GPU UPLOADS =========");
        println!("Shared Context: {}", ctx.asynchronous_uploads_enabled(),);
        println!("F1     : Upload Texture 2048x2048");
        println!("F2     : Upload Texture 4096x4096");
        println!("F3     : Upload Vertex Buffer");
        println!("F4     : Upload Uniform Buffer");
        println!("F5     : Upload Shader Storage Buffer");
        println!("F6     : Cancel Pending Uploads");
        println!("Escape : Exit");
        println!("============================================");

        if !ctx.asynchronous_uploads_enabled() {
            return Err(EngineError::OpenGlContextCreation);
        }

        self.create_geometry(&mut ctx)?;

        self.submit_texture(&mut ctx, 2048)?;

        Ok(())
    }

    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        let input = window.input();

        let texture_small = input.is_key_pressed(Key::F1);

        let texture_large = input.is_key_pressed(Key::F2);

        let vertex_buffer = input.is_key_pressed(Key::F3);

        let uniform_buffer = input.is_key_pressed(Key::F4);

        let shader_storage_buffer = input.is_key_pressed(Key::F5);

        let cancel = input.is_key_pressed(Key::F6);

        let close = input.is_key_pressed(Key::Escape);

        if close {
            window.close();

            return Ok(());
        }

        if cancel {
            self.cancel_uploads();
        }

        let mut ctx = window.render_context();

        if texture_small {
            self.submit_texture(&mut ctx, 2048)?;
        }

        if texture_large {
            self.submit_texture(&mut ctx, 4096)?;
        }

        if vertex_buffer {
            self.submit_vertex_buffer(&mut ctx)?;
        }

        if uniform_buffer {
            self.submit_uniform_buffer(&mut ctx)?;
        }

        if shader_storage_buffer {
            self.submit_shader_storage_buffer(&mut ctx)?;
        }

        self.collect_uploads(&mut ctx)?;

        if let (Some(mesh), Some(shader), Some(texture)) = (self.mesh, self.shader, self.texture) {
            ctx.bind_shader(shader)?;

            ctx.set_uniform_int(shader, "uTexture", 0)?;

            ctx.bind_texture(texture, 0)?;

            ctx.draw_mesh(mesh, shader)?;

            ctx.unbind_texture(0)?;
        }

        Ok(())
    }

    fn on_destroy(&mut self, window: &mut Window) {
        self.cancel_uploads();

        let mut ctx = window.render_context();

        if let Err(error) = self.collect_uploads(&mut ctx) {
            eprintln!("[Upload Collection] {error}");
        }

        if let Some(texture) = self.texture.take()
            && let Err(error) = ctx.delete_texture(texture)
        {
            eprintln!("[Texture Cleanup] {error}");
        }

        for resource in self.resources.drain(..) {
            if let Err(error) = Self::destroy_resource(&mut ctx, resource) {
                eprintln!("[Resource Cleanup] {error}");
            }
        }

        if let Some(mesh) = self.mesh.take()
            && let Err(error) = ctx.delete_mesh(mesh)
        {
            eprintln!("[Mesh Cleanup] {error}");
        }

        if let Some(shader) = self.shader.take()
            && let Err(error) = ctx.delete_shader(shader)
        {
            eprintln!("[Shader Cleanup] {error}");
        }
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Profiling".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            vsync: VSync::Disabled,
            asynchronous_uploads: true,
            ..Default::default()
        },
        Sandbox::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}
