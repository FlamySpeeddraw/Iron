use std::collections::HashMap;

use glow::HasContext;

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
    active_shader: Option<ShaderId>,
    shaders: ResourceStorage<Shader, ShaderResource>,
    vertex_buffers: ResourceStorage<VertexBuffer, VertexBufferResource>,
    vertex_arrays: ResourceStorage<VertexArray, VertexArrayResource>,
    meshes: ResourceStorage<Mesh, MeshResource>,
    uniform_buffers: ResourceStorage<UniformBuffer, UniformBufferResource>,
    uniform_buffer_bindings: HashMap<u32, UniformBufferId>,
    capabilities: GraphicsCapabilities,
    shader_storage_buffers: ResourceStorage<ShaderStorageBuffer, ShaderStorageBufferResource>,
    shader_storage_buffer_bindings: HashMap<u32, ShaderStorageBufferId>,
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
}

impl Renderer {
    pub(crate) fn new(mut gl: glow::Context, clear_color: [f32; 4], debug_enabled: bool) -> Self {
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
            shaders: ResourceStorage::new(owner),
            vertex_buffers: ResourceStorage::new(owner),
            vertex_arrays: ResourceStorage::new(owner),
            meshes: ResourceStorage::new(owner),
            render_state,
            active_shader: None,
            uniform_buffers: ResourceStorage::new(owner),
            uniform_buffer_bindings: HashMap::new(),
            capabilities,
            shader_storage_buffers: ResourceStorage::new(owner),
            shader_storage_buffer_bindings: HashMap::new(),
            materials: ResourceStorage::new(owner),
            textures: ResourceStorage::new(owner),
            texture_bindings,
            active_texture_unit: 0,
            samplers: ResourceStorage::new(owner),
            sampler_bindings,
            models: ResourceStorage::new(owner),
            assets: AssetManager::new(),
            cubemaps: ResourceStorage::new(owner),
            cubemap_bindings: vec![None; texture_unit_count],
            framebuffers: ResourceStorage::new(owner),
            renderbuffers: ResourceStorage::new(owner),
            active_framebuffer: None,
            viewport: None,
            scissor_rect: None,
            camera_uniform_buffer: None,
            instance_buffers: ResourceStorage::new(owner),
            compute_shaders: ResourceStorage::new(owner),
            compute_limits,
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
        self.poll_shader_hot_reload();

        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }

        self.active_framebuffer = None;

        self.disable_scissor()?;

        self.set_viewport(Viewport::full(width, height))?;

        self.clear();

        Ok(())
    }

    pub(crate) fn end_frame(&self) {
        self.debug.check_errors(&self.gl, "End frame");
    }

    pub(crate) fn shutdown(&mut self) {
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

        self.camera_uniform_buffer = None;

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

        state.apply(&self.gl, Some(&self.render_state));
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

        self.bind_shader(shader_id)?;
        self.set_render_state(state);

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
}
