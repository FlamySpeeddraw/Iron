use std::collections::HashMap;

use crate::graphics::resources::DeferredResourceQueue;

use glow::HasContext;

use crate::graphics::resources::ResourceKind;

use crate::{
    error::{EngineError, EngineResult},
    graphics::{
        buffers::{
            ShaderStorageBuffer, ShaderStorageBufferId, ShaderStorageBufferResource, UniformBuffer,
            UniformBufferId, UniformBufferResource, VertexBuffer, VertexBufferResource,
        },
        geometry::{Mesh, MeshResource, VertexArray, VertexArrayResource},
        materials::{Material, MaterialId, MaterialResource, MaterialTexture},
        models::{Model, ModelResource},
        resources::{RendererId, ResourceStorage},
        samplers::{Sampler, SamplerId, SamplerResource},
        shaders::{Shader, ShaderId, ShaderResource, UniformValue},
        textures::{Texture2D, TextureId, TextureResource},
    },
};

use crate::graphics::compute::{ComputeLimits, ComputeShader, ComputeShaderResource};

use crate::graphics::instancing::{InstanceBuffer, InstanceBufferResource};

use crate::graphics::camera::CameraUniformBuffer;

use crate::graphics::framebuffers::{
    Framebuffer, FramebufferId, FramebufferResource, Renderbuffer, RenderbufferResource,
};

use crate::{ScissorRect, Viewport};

use crate::graphics::textures::{CubemapId, CubemapResource, TextureCube};

use crate::assets::AssetManager;

use super::{capabilities::GraphicsCapabilities, debug::DebugOutput, render_state::RenderState};

#[path = "renderer_operations/mod.rs"]
mod renderer_operations;

pub(crate) struct Renderer {
    gl: glow::Context,
    debug: DebugOutput,
    clear_color: [f32; 4],
    render_state: RenderState,
    shader_cache: crate::graphics::shaders::ShaderCache,
    pub(super) pipelines: crate::graphics::pipelines::PipelineCache,
    active_shader: Option<ShaderId>,
    shaders: ResourceStorage<Shader, ShaderResource>,
    vertex_buffers: ResourceStorage<VertexBuffer, VertexBufferResource>,
    vertex_arrays: ResourceStorage<VertexArray, VertexArrayResource>,
    meshes: ResourceStorage<Mesh, MeshResource>,
    uniform_buffers: ResourceStorage<UniformBuffer, UniformBufferResource>,
    uniform_buffer_bindings: HashMap<u32, (UniformBufferId, Option<crate::GpuAllocationId>)>,
    indirect: crate::graphics::indirect::IndirectFunctions,
    capabilities: GraphicsCapabilities,
    shader_storage_buffers: ResourceStorage<ShaderStorageBuffer, ShaderStorageBufferResource>,
    shader_storage_buffer_bindings:
        HashMap<u32, (ShaderStorageBufferId, Option<crate::GpuAllocationId>)>,
    materials: ResourceStorage<Material, MaterialResource>,
    textures: ResourceStorage<Texture2D, TextureResource>,
    texture_bindings: Vec<Option<TextureId>>,
    active_texture_unit: u32,
    samplers: ResourceStorage<Sampler, SamplerResource>,
    sampler_bindings: Vec<Option<SamplerId>>,
    models: ResourceStorage<Model, ModelResource>,
    assets: AssetManager,
    cubemaps: ResourceStorage<TextureCube, CubemapResource>,
    cubemap_bindings: Vec<Option<CubemapId>>,
    framebuffers: ResourceStorage<Framebuffer, FramebufferResource>,
    renderbuffers: ResourceStorage<Renderbuffer, RenderbufferResource>,
    active_framebuffer: Option<FramebufferId>,
    viewport: Option<Viewport>,
    scissor_rect: Option<ScissorRect>,
    camera_uniform_buffer: Option<CameraUniformBuffer>,
    instance_buffers: ResourceStorage<InstanceBuffer, InstanceBufferResource>,
    compute_shaders: ResourceStorage<ComputeShader, ComputeShaderResource>,
    compute_limits: ComputeLimits,
    owner: RendererId,
    semaphore_serial: u64,
    semaphores: std::collections::HashMap<u64, crate::graphics::synchronization::NativeSemaphore>,
    deferred_resources: DeferredResourceQueue,
    heaps:
        ResourceStorage<crate::graphics::memory::GpuHeap, crate::graphics::memory::GpuHeapResource>,
    allocations:
        ResourceStorage<crate::GpuAllocationInfo, crate::graphics::memory::GpuAllocationResource>,
    upload_reservations: HashMap<crate::GpuUploadId, (crate::GpuUploadHandle, u64)>,
    resource_budget: Option<crate::ResourceBudget>,
    shared_gpu_context: Option<crate::graphics::shared_context::SharedGpuContext>,
    pub(super) profiler: crate::profiling::RendererProfiler,
}

impl Renderer {
    pub(crate) fn new(
        mut gl: glow::Context,
        clear_color: [f32; 4],
        debug_enabled: bool,
        load: impl FnMut(&str) -> *const std::ffi::c_void,
    ) -> Self {
        let owner = RendererId::new();
        let debug = DebugOutput::new(&mut gl, debug_enabled);
        let render_state = RenderState::default();

        render_state.apply(&gl, None);

        let capabilities = GraphicsCapabilities::detect(&gl);

        let texture_unit_count = capabilities.max_combined_texture_image_units as usize;

        let texture_bindings = vec![None; texture_unit_count];
        let sampler_bindings = vec![None; texture_unit_count];

        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.enable(glow::TEXTURE_CUBE_MAP_SEAMLESS);
        }

        let compute_limits = ComputeLimits::query(&gl);

        Self {
            gl,
            debug,
            clear_color,
            shaders: ResourceStorage::new(owner, ResourceKind::Shader),
            vertex_buffers: ResourceStorage::new(owner, ResourceKind::VertexBuffer),
            vertex_arrays: ResourceStorage::new(owner, ResourceKind::VertexArray),
            meshes: ResourceStorage::new(owner, ResourceKind::Mesh),
            render_state,
            shader_cache: Default::default(),
            pipelines: crate::graphics::pipelines::PipelineCache::new(owner),
            active_shader: None,
            uniform_buffers: ResourceStorage::new(owner, ResourceKind::UniformBuffer),
            uniform_buffer_bindings: HashMap::new(),
            indirect: crate::graphics::indirect::IndirectFunctions::load(
                capabilities.version,
                load,
            ),
            capabilities,
            shader_storage_buffers: ResourceStorage::new(owner, ResourceKind::ShaderStorageBuffer),
            shader_storage_buffer_bindings: HashMap::new(),
            materials: ResourceStorage::new(owner, ResourceKind::Material),
            textures: ResourceStorage::new(owner, ResourceKind::Texture),
            texture_bindings,
            active_texture_unit: 0,
            samplers: ResourceStorage::new(owner, ResourceKind::Sampler),
            sampler_bindings,
            models: ResourceStorage::new(owner, ResourceKind::Model),
            assets: AssetManager::new(),
            cubemaps: ResourceStorage::new(owner, ResourceKind::Cubemap),
            cubemap_bindings: vec![None; texture_unit_count],
            framebuffers: ResourceStorage::new(owner, ResourceKind::Framebuffer),
            renderbuffers: ResourceStorage::new(owner, ResourceKind::Renderbuffer),
            active_framebuffer: None,
            viewport: None,
            scissor_rect: None,
            camera_uniform_buffer: None,
            instance_buffers: ResourceStorage::new(owner, ResourceKind::InstanceBuffer),
            compute_shaders: ResourceStorage::new(owner, ResourceKind::ComputeShader),
            compute_limits,
            owner,
            semaphore_serial: 0,
            semaphores: Default::default(),
            deferred_resources: DeferredResourceQueue::new(),
            heaps: ResourceStorage::new(owner, ResourceKind::GpuHeap),
            allocations: ResourceStorage::new(owner, ResourceKind::GpuAllocation),
            upload_reservations: HashMap::new(),
            resource_budget: None,
            shared_gpu_context: None,
            profiler: crate::profiling::RendererProfiler::new(),
        }
    }

    pub(crate) fn set_texture_label(
        &mut self,
        id: crate::TextureId,
        label: String,
    ) -> EngineResult<()> {
        if self.textures.set_label(id, label) {
            Ok(())
        } else {
            Err(EngineError::InvalidGraphicsResource)
        }
    }

    pub(crate) fn texture_label(&self, id: crate::TextureId) -> Option<&str> {
        self.textures.label(id)
    }

    pub(crate) fn set_shader_label(
        &mut self,
        id: crate::ShaderId,
        label: String,
    ) -> EngineResult<()> {
        if self.shaders.set_label(id, label) {
            Ok(())
        } else {
            Err(EngineError::InvalidGraphicsResource)
        }
    }

    pub(crate) fn shader_label(&self, id: crate::ShaderId) -> Option<&str> {
        self.shaders.label(id)
    }

    pub(crate) fn set_mesh_label(&mut self, id: crate::MeshId, label: String) -> EngineResult<()> {
        if self.meshes.set_label(id, label) {
            Ok(())
        } else {
            Err(EngineError::InvalidGraphicsResource)
        }
    }

    pub(crate) fn mesh_label(&self, id: crate::MeshId) -> Option<&str> {
        self.meshes.label(id)
    }

    pub(crate) fn set_uniform_buffer_label(
        &mut self,
        id: crate::UniformBufferId,
        label: String,
    ) -> EngineResult<()> {
        if self.uniform_buffers.set_label(id, label) {
            Ok(())
        } else {
            Err(EngineError::InvalidGraphicsResource)
        }
    }

    pub(crate) fn uniform_buffer_label(&self, id: crate::UniformBufferId) -> Option<&str> {
        self.uniform_buffers.label(id)
    }

    pub(crate) fn set_shader_storage_buffer_label(
        &mut self,
        id: crate::ShaderStorageBufferId,
        label: String,
    ) -> EngineResult<()> {
        if self.shader_storage_buffers.set_label(id, label) {
            Ok(())
        } else {
            Err(EngineError::InvalidGraphicsResource)
        }
    }

    pub(crate) fn shader_storage_buffer_label(
        &self,
        id: crate::ShaderStorageBufferId,
    ) -> Option<&str> {
        self.shader_storage_buffers.label(id)
    }

    pub(crate) fn resource_statistics(&self) -> crate::ResourceStatistics {
        use crate::graphics::resources::image_bytes;
        let mut bytes = self
            .gpu_transfer_statistics()
            .map_or(0, |s| s.staging_bytes);
        let mut measured = 0usize;
        for value in self.vertex_buffers.values() {
            bytes = bytes.saturating_add(value.size() as u64);
            measured += 1;
        }
        for value in self.uniform_buffers.values() {
            bytes = bytes.saturating_add(value.size() as u64);
            measured += 1;
        }
        for value in self.shader_storage_buffers.values() {
            bytes = bytes.saturating_add(value.size() as u64);
            measured += 1;
        }
        for value in self.instance_buffers.values() {
            bytes = bytes.saturating_add(
                (value.capacity() as u64).saturating_mul(crate::InstanceData::SIZE as u64),
            );
            measured += 1;
        }
        for value in self.meshes.values() {
            bytes = bytes.saturating_add((value.index_count() as u64).saturating_mul(4));
            measured += 1;
        }
        for value in self.textures.values() {
            bytes = bytes.saturating_add(image_bytes(
                value.width(),
                value.height(),
                if value.config().generate_mipmaps {
                    32 - value.width().max(value.height()).leading_zeros()
                } else {
                    1
                },
                value.format().bytes_per_pixel(),
            ));
            measured += 1;
        }
        for value in self.cubemaps.values() {
            bytes = bytes.saturating_add(
                image_bytes(
                    value.size(),
                    value.size(),
                    value.mip_levels(),
                    value.format().bytes_per_pixel(),
                )
                .saturating_mul(6),
            );
            measured += 1;
        }
        for value in self.renderbuffers.values() {
            bytes = bytes.saturating_add(image_bytes(
                value.size().0,
                value.size().1,
                1,
                value.format().bytes_per_pixel(),
            ));
            measured += 1;
        }
        let live_resources = self.shaders.values().count()
            + self.vertex_buffers.values().count()
            + self.vertex_arrays.values().count()
            + self.meshes.values().count()
            + self.uniform_buffers.values().count()
            + self.shader_storage_buffers.values().count()
            + self.materials.values().count()
            + self.textures.values().count()
            + self.samplers.values().count()
            + self.models.values().count()
            + self.cubemaps.values().count()
            + self.framebuffers.values().count()
            + self.renderbuffers.values().count()
            + self.instance_buffers.values().count()
            + self.compute_shaders.values().count();
        crate::ResourceStatistics {
            live_resources,
            estimated_gpu_bytes: bytes,
            unmeasured_resources: live_resources - measured,
            deferred_resources: self.deferred_resources.len(),
        }
    }

    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = [r, g, b, a];
    }

    pub fn clear_color(&self) -> [f32; 4] {
        self.clear_color
    }

    pub(crate) fn clear(&self) {
        let [r, g, b, a] = self.clear_color;

        unsafe {
            if !self.render_state.depth_write {
                self.gl.depth_mask(true);
            }

            self.gl.clear_color(r, g, b, a);

            self.gl
                .clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            if !self.render_state.depth_write {
                self.gl.depth_mask(false);
            }
        }
    }

    pub(crate) fn begin_frame(&mut self, width: i32, height: i32) -> EngineResult<()> {
        let start = self.profiler.enabled().then(std::time::Instant::now);
        self.collect_gpu_uploads();
        self.collect_deferred_resources()?;

        self.poll_shader_hot_reload();

        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }

        self.active_framebuffer = None;

        self.disable_scissor()?;

        self.set_viewport(Viewport::full(width, height))?;

        if let Some(start) = start {
            self.profiler.begin_frame(&self.gl, start);
        }

        self.clear();

        Ok(())
    }

    pub(crate) fn end_frame(&mut self) {
        self.profiler.end_frame(&self.gl);
        if self.profiler.measures_resources() {
            self.profiler.record_memory(self.resource_statistics());
        }

        self.debug.check_errors(&self.gl, "End frame");
    }

    pub(crate) fn shutdown(&mut self) {
        self.pipelines.clear();
        self.shader_cache.clear(&self.gl);
        self.profiler.shutdown(&self.gl);
        self.shutdown_shared_gpu_context();
        for (_, sync) in self.semaphores.drain() {
            sync.destroy(&self.gl)
        }
        self.finish_deferred_resources();

        if let Some(camera) = self.camera_uniform_buffer.take()
            && let Err(error) = self.delete_uniform_buffer(camera.id)
        {
            eprintln!("[Camera buffer cleanup] {error}");
        }

        if self.debug_context_enabled_for_diagnostics() {
            let report = self.resource_leak_report();

            if !report.is_empty() {
                eprintln!("[Resource Diagnostics]\n{report}");
            }
        }

        let statistics = self.resource_statistics();
        if statistics.live_resources > 0 {
            eprintln!("[Resources] Shutdown cleanup: {statistics:?}");
        }
        self.unbind_shader();

        unsafe {
            self.gl.bind_vertex_array(None);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }

        self.assets.clear();
        self.models.drain().for_each(drop);
        self.materials.drain().for_each(drop);

        for (binding, _) in self.uniform_buffer_bindings.drain() {
            unsafe {
                self.gl
                    .bind_buffer_base(glow::UNIFORM_BUFFER, binding, None);
            }
        }

        unsafe {
            self.gl.bind_buffer(glow::UNIFORM_BUFFER, None);
        }

        if self.capabilities.supports_ssbo {
            for (binding, _) in self.shader_storage_buffer_bindings.drain() {
                unsafe {
                    self.gl
                        .bind_buffer_base(glow::SHADER_STORAGE_BUFFER, binding, None);
                }
            }

            unsafe {
                self.gl.bind_buffer(glow::SHADER_STORAGE_BUFFER, None);
            }
        }

        for array in self.vertex_arrays.drain() {
            array.destroy(&self.gl);
        }

        for mesh in self.meshes.drain() {
            let (_, _, index_buffer) = mesh.into_parts();

            index_buffer.destroy(&self.gl);
        }

        for buffer in self.instance_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for buffer in self.vertex_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for buffer in self.uniform_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for buffer in self.shader_storage_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for sampler in self.samplers.drain() {
            sampler.destroy(&self.gl);
        }

        self.sampler_bindings.fill(None);

        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }

        self.active_framebuffer = None;

        for framebuffer in self.framebuffers.drain() {
            framebuffer.destroy(&self.gl);
        }

        for renderbuffer in self.renderbuffers.drain() {
            renderbuffer.destroy(&self.gl);
        }

        for texture in self.textures.drain() {
            texture.destroy(&self.gl);
        }

        self.texture_bindings.fill(None);

        unsafe {
            self.gl.active_texture(glow::TEXTURE0);
        }

        self.active_texture_unit = 0;

        for cubemap in self.cubemaps.drain() {
            cubemap.destroy(&self.gl);
        }

        self.cubemap_bindings.fill(None);

        for shader in self.shaders.drain() {
            shader.destroy(&self.gl);
        }

        for shader in self.compute_shaders.drain() {
            shader.destroy(&self.gl);
        }

        self.debug.check_errors(&self.gl, "Renderer shutdown");

        self.debug.shutdown(&self.gl);
    }

    pub(crate) fn render_state(&self) -> RenderState {
        self.render_state
    }

    pub(crate) fn set_render_state(&mut self, state: RenderState) {
        if self.render_state == state {
            return;
        }

        self.pipelines.forget_binding();
        state.apply(&self.gl, Some(&self.render_state));
        self.profiler.record_render_state_change();
        self.render_state = state;
    }

    pub(crate) fn reset_render_state(&mut self) {
        self.set_render_state(RenderState::default());
    }

    fn check_gl_error(&self) -> EngineResult<()> {
        let error = unsafe { self.gl.get_error() };

        if error != glow::NO_ERROR {
            return Err(EngineError::OpenGlError(error));
        }

        Ok(())
    }

    pub(crate) fn capabilities(&self) -> &GraphicsCapabilities {
        &self.capabilities
    }

    pub(crate) fn apply_material(&mut self, id: MaterialId) -> EngineResult<ShaderId> {
        let material = self
            .materials
            .get(id)
            .ok_or(EngineError::InvalidGraphicsResource)?;

        let shader_id = material.shader();
        let state = material.render_state();

        let uniforms: Vec<(String, UniformValue)> = material
            .uniforms()
            .iter()
            .map(|(name, value)| (name.clone(), *value))
            .collect();

        let textures: Vec<(String, MaterialTexture)> = material
            .textures()
            .iter()
            .map(|(name, binding)| (name.clone(), *binding))
            .collect();

        for (_, binding) in &textures {
            self.validate_material_texture(*binding)?;
        }

        {
            let shader = self
                .shaders
                .get_mut(shader_id)
                .ok_or(EngineError::InvalidGraphicsResource)?;

            for (name, value) in &uniforms {
                shader.validate_uniform_value(&self.gl, name, value)?;
            }

            for (name, binding) in &textures {
                shader.validate_uniform_value(
                    &self.gl,
                    name,
                    &UniformValue::Int(binding.unit as i32),
                )?;
            }
        }

        self.bind_pipeline_descriptor(crate::PipelineDescriptor::new(shader_id, state))?;

        for (name, value) in uniforms {
            self.set_uniform(shader_id, &name, value)?;
        }

        for (name, binding) in textures {
            match binding.sampler {
                Some(sampler) => {
                    self.bind_texture_with_sampler(binding.texture, sampler, binding.unit)?;
                }

                None => {
                    self.unbind_sampler(binding.unit)?;

                    self.bind_texture(binding.texture, binding.unit)?;
                }
            }

            self.set_uniform(shader_id, &name, UniformValue::Int(binding.unit as i32))?;
        }

        Ok(shader_id)
    }

    fn debug_context_enabled_for_diagnostics(&self) -> bool {
        cfg!(debug_assertions)
    }
}
