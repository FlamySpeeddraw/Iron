use std::{collections::HashMap, path::Path};

use glow::HasContext;

use crate::{error::{EngineError, EngineResult}, graphics::{capabilities::GraphicsCapabilities, debug::DebugOutput, index_buffer::IndexBuffer, material::{Material, MaterialId, MaterialResource}, mesh::{Mesh, MeshId, MeshResource}, render_state::RenderState, resource::{RendererId, ResourceStorage}, shader::ShaderResource, shader_reflection::{UniformBlockInfo, UniformInfo}, shader_storage_buffer::{ShaderStorageBuffer, ShaderStorageBufferId, ShaderStorageBufferResource}, uniform::UniformValue, uniform_array::UniformArray, uniform_buffer::{UniformBuffer, UniformBufferId, UniformBufferResource}, vertex_array::{VertexArray, VertexArrayId, VertexArrayResource, VertexLayout}, vertex_buffer::{BufferUsage, VertexBuffer, VertexBufferId, VertexBufferResource}}};

use super::shader::{Shader, ShaderId};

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
    materials: ResourceStorage<Material, MaterialResource>
}


impl Renderer {
    pub(crate) fn new(mut gl: glow::Context, clear_color: [f32; 4], debug_enabled: bool) -> Self {
        let owner = RendererId::new();
        let debug = DebugOutput::new(&mut gl, debug_enabled);
        let render_state = RenderState::default();

        render_state.apply(&gl, None);

        let capabilities = GraphicsCapabilities::detect(&gl);
        
        Self { gl, debug, clear_color, shaders: ResourceStorage::new(owner), vertex_buffers: ResourceStorage::new(owner), vertex_arrays: ResourceStorage::new(owner), meshes: ResourceStorage::new(owner), render_state, active_shader: None, uniform_buffers: ResourceStorage::new(owner), uniform_buffer_bindings: HashMap::new(), capabilities, shader_storage_buffers: ResourceStorage::new(owner), shader_storage_buffer_bindings: HashMap::new(), materials: ResourceStorage::new(owner) }
    }


    pub(crate) fn create_mesh(&mut self, vertices: &[f32], indices: &[u32], layout: &VertexLayout, usage: BufferUsage) -> EngineResult<MeshId> {
        Mesh::validate(vertices, indices, layout)?;

        let vertex_buffer = self.create_vertex_buffer(vertices, usage)?;
        let vertex_array = match self.create_vertex_array(vertex_buffer, layout) {
            Ok(array) => array,

            Err(error) => {
                let _ = self.delete_vertex_buffer(vertex_buffer);

                return Err(error);
            }
        };

        let index_buffer = match IndexBuffer::new(&self.gl, indices, usage) {
            Ok(buffer) => buffer,

            Err(error) => {
                let _ = self.delete_vertex_array(vertex_array);
                let _ = self.delete_vertex_buffer(vertex_buffer);

                return Err(error);
            }
        };

        let array = self.vertex_arrays.get(vertex_array).expect("Newly created VAO is missing");

        array.bind(&self.gl);
        index_buffer.bind(&self.gl);

        let error = unsafe {
            let error = self.gl.get_error();
            
            self.gl.bind_vertex_array(None);

            error
        };

        if error != glow::NO_ERROR {
            let _ = self.delete_vertex_array(vertex_array);

            index_buffer.destroy(&self.gl);

            let _ = self.delete_vertex_buffer(vertex_buffer);

            return Err(EngineError::OpenGlError(error));
        }

        let mesh = Mesh::new(vertex_buffer, vertex_array, index_buffer);

        Ok(self.meshes.insert(mesh))
    }


    pub(crate) fn set_viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            self.gl.viewport(x, y, width, height);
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
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            if !self.render_state.depth_write {
                self.gl.depth_mask(false);
            }
        }
    }


    pub(crate) fn begin_frame(&mut self, width: i32, height: i32) {
        self.poll_shader_hot_reload();
        self.set_viewport(0, 0, width, height);
        self.clear();
    }


    pub(crate) fn end_frame(&self) {
        self.debug.check_errors(&self.gl, "End frame");
    }


    pub(crate) fn create_shader(&mut self, vertex_source: &str, fragment_source: &str) -> EngineResult<ShaderId> {
        let shader = Shader::new(&self.gl, vertex_source, fragment_source)?;

        Ok(self.shaders.insert(shader))
    }


    pub(crate) fn create_shader_from_files(&mut self, vertex_path: &Path, fragment_path: &Path) -> EngineResult<ShaderId> {
        let shader = Shader::from_files(&self.gl, vertex_path, fragment_path)?;

        Ok(self.shaders.insert(shader))
    }


    pub(crate) fn bind_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        let shader = self.shaders.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        if self.active_shader == Some(id) {
            return Ok(());
        }

        self.check_gl_error()?;

        shader.bind(&self.gl);
        
        self.check_gl_error()?;

        self.active_shader = Some(id);

        Ok(())
    }


    pub(crate) fn unbind_shader(&mut self) {
        if self.active_shader.is_none() {
            return;
        }

        unsafe {
            self.gl.use_program(None);
        }

        self.active_shader = None;
    }


    pub(crate) fn delete_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        if self.materials.values().any(|material| material.shader() == id) {
            return Err(EngineError::ResourceInUse);
        }

        let shader = self.shaders.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;

        if self.active_shader == Some(id) {
            self.unbind_shader();
        }

        shader.destroy(&self.gl);

        Ok(())
    }


    pub(crate) fn create_vertex_buffer(&mut self, data: &[f32], usage: BufferUsage) -> EngineResult<VertexBufferId> {
        let buffer = VertexBuffer::new(&self.gl, data, usage)?;

        Ok(self.vertex_buffers.insert(buffer))
    }


    pub(crate) fn delete_vertex_buffer(&mut self, id: VertexBufferId) -> EngineResult<()> {
        if self.vertex_arrays.values().any(|array| {
            array.vertex_buffer() == id
        }) {
            return Err(EngineError::ResourceInUse);
        }

        let buffer = self.vertex_buffers.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);

        Ok(())
    }


    pub(crate) fn create_vertex_array(&mut self, buffer_id: VertexBufferId, layout: &VertexLayout) -> EngineResult<VertexArrayId> {
        let buffer = self.vertex_buffers.get(buffer_id).ok_or(EngineError::InvalidGraphicsResource)?;
        let array = VertexArray::new(&self.gl, buffer_id, buffer, layout)?;

        Ok(self.vertex_arrays.insert(array))
    }


    pub(crate) fn delete_vertex_array(&mut self, id: VertexArrayId) -> EngineResult<()> {
        let array = self.vertex_arrays.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;

        array.destroy(&self.gl);

        Ok(())
    }


    pub(crate) fn shutdown(&mut self) {
        self.unbind_shader();

        unsafe {
            self.gl.bind_vertex_array(None);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }

        self.materials.drain().for_each(drop);

        for (binding, _) in self.uniform_buffer_bindings.drain() {
            unsafe { 
                self.gl.bind_buffer_base(glow::UNIFORM_BUFFER, binding, None);
            }
        }

        unsafe {
            self.gl.bind_buffer(glow::UNIFORM_BUFFER, None);
        }

        if self.capabilities.supports_ssbo {
            for (binding, _) in self.shader_storage_buffer_bindings.drain() {
                unsafe {
                    self.gl.bind_buffer_base(glow::SHADER_STORAGE_BUFFER, binding, None);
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

        for buffer in self.vertex_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for buffer in self.uniform_buffers.drain() {
            buffer.destroy(&self.gl);
        }

        for shader in self.shaders.drain() {
            shader.destroy(&self.gl);
        }

        self.debug.check_errors(&self.gl, "Renderer shutdown");
        self.debug.shutdown(&self.gl);
    }


    pub(crate) fn draw_triangles(&mut self, array_id: VertexArrayId, shader_id: ShaderId) -> EngineResult<()> {
        self.validate_uniform_blocks(shader_id)?;
        self.bind_shader(shader_id)?;

        let array = self.vertex_arrays.get(array_id).ok_or(EngineError::InvalidGraphicsResource)?;

        array.bind(&self.gl);

        unsafe {
            self.gl.draw_arrays(glow::TRIANGLES, 0, array.vertex_count());
            self.gl.bind_vertex_array(None);
        }

        Ok(())
    }


    pub(crate) fn draw_mesh(&mut self, mesh_id: MeshId, shader_id: ShaderId) -> EngineResult<()> {
        self.validate_uniform_blocks(shader_id)?;
        self.bind_shader(shader_id)?;

        let mesh = self.meshes.get(mesh_id).ok_or(EngineError::InvalidGraphicsResource)?;
        let array = self.vertex_arrays.get(mesh.vertex_array()).ok_or(EngineError::InvalidGraphicsResource)?;

        array.bind(&self.gl);

        unsafe {
            self.gl.draw_elements(glow::TRIANGLES, mesh.index_count(), glow::UNSIGNED_INT, 0);
            self.gl.bind_vertex_array(None);
        }

        Ok(())
    }


    pub(crate) fn delete_mesh(&mut self, id: MeshId) -> EngineResult<()> {
        let mesh = self.meshes.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;
        let (vertex_buffer, vertex_array, index_buffer) = mesh.into_parts();

        self.delete_vertex_array(vertex_array)?;
        index_buffer.destroy(&self.gl);
        self.delete_vertex_buffer(vertex_buffer)?;

        Ok(())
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


    pub(crate) fn has_uniform(&mut self, shader_id: ShaderId, name: &str) -> EngineResult<bool> {
        let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        shader.has_uniform(&self.gl, name)
    }


    pub(crate) fn set_uniform(&mut self, shader_id: ShaderId, name: &str, value: UniformValue) -> EngineResult<()> {
        let location = {
            let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;
            let location = shader.prepare_uniform(&self.gl, name, &value)?;

            if shader.is_uniform_value_cached(&location, &value) {
                return Ok(());
            }

            location
        };

        self.check_gl_error()?;
        self.bind_shader(shader_id)?;
        
        value.upload(&self.gl, &location);

        let result = self.check_gl_error();

        let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        if let Err(error) = result {
            shader.invalidate_uniform_values();

            return Err(error);
        }

        shader.cache_uniform_value(location, value);

        Ok(())
    }


    pub(crate) fn shader_uniforms(&self, shader_id: ShaderId) -> EngineResult<Vec<UniformInfo>> {
        let shader = self.shaders.get(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(shader.uniforms().to_vec())
    }


    pub(crate) fn shader_uniform_info(&self, shader_id: ShaderId, name: &str) -> EngineResult<Option<UniformInfo>> {
        let shader = self.shaders.get(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(shader.uniform_info(name)?.cloned())
    }


    fn check_gl_error(&self) -> EngineResult<()> {
        let error = unsafe {
            self.gl.get_error()
        };

        if error != glow::NO_ERROR {
            return Err(EngineError::OpenGlError(error));
        }

        Ok(())
    }


    pub(crate) fn set_uniform_array(&mut self, shader_id: ShaderId, name: &str, values: UniformArray<'_>) -> EngineResult<()> {
        let location = {
            let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

            shader.prepare_uniform_array(&self.gl, name, &values)?
        };

        self.check_gl_error()?;
        self.bind_shader(shader_id)?;

        values.upload(&self.gl, &location);

        let result = self.check_gl_error();
        let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        shader.invalidate_uniform_values();

        result
    }


    pub(crate) fn max_uniform_block_size(&self) -> usize {
        self.capabilities.max_uniform_block_size
    }


    pub(crate) fn max_uniform_buffer_bindings(&self) -> u32 {
        self.capabilities.max_uniform_buffer_bindings
    }


    fn validate_uniform_binding(&self, binding: u32) -> EngineResult<()> {
        if binding >= self.capabilities.max_uniform_buffer_bindings {
            return Err(EngineError::InvalidUniformBindingPoint { binding, maximum: self.capabilities.max_uniform_buffer_bindings });
        }

        Ok(())
    }


    pub(crate) fn create_uniform_buffer(&mut self, size: usize, usage: BufferUsage) -> EngineResult<UniformBufferId> {
        let maximum = self.capabilities.max_uniform_block_size.min(i32::MAX as usize);

        if size == 0 || size > maximum {
            return Err(EngineError::InvalidUniformBufferSize { size, maximum });
        }

        self.check_gl_error()?;

        let buffer = UniformBuffer::new(&self.gl, size, usage)?;

        Ok(self.uniform_buffers.insert(buffer))
    }


    pub(crate) fn update_uniform_buffer(&self, id: UniformBufferId, offset: usize, data: &[u8]) -> EngineResult<()> {
        let buffer = self.uniform_buffers.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        self.check_gl_error()?;

        buffer.update(&self.gl, offset, data)
    }


    pub(crate) fn bind_uniform_buffer(&mut self, id: UniformBufferId, binding: u32) -> EngineResult<()> {
        self.validate_uniform_binding(binding)?;

        let buffer = self.uniform_buffers.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        if self.uniform_buffer_bindings.get(&binding) == Some(&id) {
            return Ok(());
        }

        self.check_gl_error()?;

        buffer.bind(&self.gl, binding);

        self.check_gl_error()?;
        self.uniform_buffer_bindings.insert(binding, id);

        Ok(())
    }

    pub(crate) fn unbind_uniform_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.validate_uniform_binding(binding)?;

        if !self.uniform_buffer_bindings.contains_key(&binding) {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_buffer_base(glow::UNIFORM_BUFFER, binding, None);
        }

        self.check_gl_error()?;
        self.uniform_buffer_bindings.remove(&binding);

        Ok(())
    }


    pub(crate) fn delete_uniform_buffer(&mut self, id: UniformBufferId) -> EngineResult<()> {
        if self.uniform_buffers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let bindings: Vec<u32> = self.uniform_buffer_bindings.iter().filter_map(|(&binding, &buffer)| {
            if buffer == id {
                Some(binding)
            } else {
                None
            }
        }).collect();

        for binding in bindings {
            self.unbind_uniform_buffer(binding)?;
        }

        let buffer = self.uniform_buffers.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);

        Ok(())
    }


    pub(crate) fn shader_uniform_blocks(&self, id: ShaderId) -> EngineResult<&[UniformBlockInfo]> {
        let shader = self.shaders.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(shader.uniform_blocks())
    }


    pub(crate) fn bind_uniform_block(&mut self, shader_id: ShaderId, name: &str, binding: u32) -> EngineResult<()> {
        self.validate_uniform_binding(binding)?;

        self.check_gl_error()?;

        let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        shader.bind_uniform_block(&self.gl, name, binding)
    }


    fn validate_uniform_blocks(&self, shader_id: ShaderId) -> EngineResult<()> {
        let shader = self.shaders.get(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        for block in shader.uniform_blocks() {
            let binding = shader.uniform_block_binding(block.index);
            let buffer_id = self.uniform_buffer_bindings.get(&binding).ok_or(EngineError::UniformBindingNotFound { binding })?;
            let buffer = self.uniform_buffers.get(*buffer_id).ok_or(EngineError::InvalidGraphicsResource)?;

            if buffer.size() < block.size {
                return Err(EngineError::UniformBufferTooSmall { required: block.size, available: buffer.size() });
            }
        }

        Ok(())
    }


    pub(crate) fn set_shader_hot_reload(&mut self, id: ShaderId, enabled: bool) -> EngineResult<()> {
        let shader = self.shaders.get_mut(id).ok_or(EngineError::InvalidGraphicsResource)?;

        shader.set_hot_reload(enabled)
    }



    pub(crate) fn reload_shader(&mut self, id: ShaderId, force: bool) -> EngineResult<bool> {
        let sources = {
            let shader = self.shaders.get_mut(id).ok_or(EngineError::InvalidGraphicsResource)?;

            shader.reload_sources(force)?
        };

        let Some(sources) = sources else {
            return Ok(false);
        };

        self.check_gl_error()?;

        let mut replacement = Shader::new(&self.gl, &sources.vertex, &sources.fragment)?;
        let restore_result = {
            let previous = self.shaders.get(id).expect("Shader disappeared during reload");

            replacement.restore_uniform_block_bindings(&self.gl, previous)
        };

        if let Err(error) = restore_result {
            replacement.destroy(&self.gl);

            return Err(error);
        }

        if self.active_shader == Some(id) {
            self.unbind_shader();
        }

        let shader = self.shaders.get_mut(id).expect("Shader disappeared during reload");

        shader.replace_program(replacement, &self.gl);

        Ok(true)
    }


    pub(crate) fn poll_shader_hot_reload(&mut self) {
        let pending: Vec<ShaderId> = self.shaders.iter_mut().filter_map(|(id, shader)| {
            if shader.should_check_reload() {
                Some(id)
            } else {
                None
            }
        }).collect();

        for id in pending {
            match self.reload_shader(id, false) {
                Ok(true) => {
                    println!("[Shader] Reloaded {:?}", id);
                }

                Ok(false) => {}

                Err(error) => {
                    eprintln!("[Shader] Reload failed for {:?}: {}", id, error);
                }
            }
        }
    }


    pub(crate) fn capabilities(&self) -> &GraphicsCapabilities {
        &self.capabilities
    }


    fn require_ssbo(&self) -> EngineResult<()> {
        if !self.capabilities.supports_ssbo {
            return Err(EngineError::UnsupportedGraphicsFeature { feature: "Shader Storage Buffer Objects" });
        }

        Ok(())
    }


    fn validate_shader_storage_binding(&self, binding: u32) -> EngineResult<()> {
        self.require_ssbo()?;

        let maximum = self.capabilities.max_shader_storage_buffer_bindings;

        if binding >= maximum {
            return Err(EngineError::InvalidShaderStorageBindingPoint { binding, maximum });
        }

        Ok(())
    }


    pub(crate) fn create_shader_storage_buffer(&mut self, size: usize, usage: BufferUsage) -> EngineResult<ShaderStorageBufferId> {
        self.require_ssbo()?;

        let maximum = self.capabilities.max_shader_storage_block_size.min(i32::MAX as usize);

        if size == 0 || size > maximum {
            return Err(EngineError::InvalidShaderStorageBufferSize { size, maximum });
        }

        self.check_gl_error()?;

        let buffer = ShaderStorageBuffer::new(&self.gl, size, usage)?;

        Ok(self.shader_storage_buffers.insert(buffer))
    }


    pub(crate) fn update_shader_storage_buffer(&self, id: ShaderStorageBufferId, offset: usize, data: &[u8]) -> EngineResult<()> {
        self.require_ssbo()?;

        let buffer = self.shader_storage_buffers.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        self.check_gl_error()?;

        buffer.update(&self.gl, offset, data)
    }


    pub(crate) fn read_shader_storage_buffer(&self, id: ShaderStorageBufferId, offset: usize, data: &mut [u8]) -> EngineResult<()> {
        self.require_ssbo()?;

        let buffer = self.shader_storage_buffers.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        self.check_gl_error()?;

        buffer.read(&self.gl, offset, data)
    }


    pub(crate) fn bind_shader_storage_buffer(&mut self, id: ShaderStorageBufferId, binding: u32) -> EngineResult<()> {
        self.validate_shader_storage_binding(binding)?;

        let buffer = self.shader_storage_buffers.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        if self.shader_storage_buffer_bindings.get(&binding) == Some(&id) {
            return Ok(());
        }

        self.check_gl_error()?;

        buffer.bind(&self.gl, binding);

        self.check_gl_error()?;
        self.shader_storage_buffer_bindings.insert(binding, id);

        Ok(())
    }


    pub(crate) fn unbind_shader_storage_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.validate_shader_storage_binding(binding)?;

        if !self.shader_storage_buffer_bindings.contains_key(&binding) {
            return Ok(());
        }

        self.check_gl_error()?;

        unsafe {
            self.gl.bind_buffer_base(glow::SHADER_STORAGE_BUFFER, binding, None);
        }

        self.check_gl_error()?;
        self.shader_storage_buffer_bindings.remove(&binding);

        Ok(())
    }


    pub(crate) fn delete_shader_storage_buffer(&mut self, id: ShaderStorageBufferId) -> EngineResult<()> {
        self.require_ssbo()?;

        if self.shader_storage_buffers.get(id).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let bindings: Vec<u32> = self.shader_storage_buffer_bindings.iter().filter_map(|(&binding, &buffer)| {
            if buffer == id {
                Some(binding)
            } else {
                None
            }
        }).collect();

        for binding in bindings {
            self.unbind_shader_storage_buffer(binding)?;
        }

        let buffer = self.shader_storage_buffers.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;

        buffer.destroy(&self.gl);

        Ok(())
    }


    pub(crate) fn shader_storage_barrier(&self) -> EngineResult<()> {
        self.require_ssbo()?;
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::SHADER_STORAGE_BARRIER_BIT);
        }

        self.check_gl_error()
    }


    pub(crate) fn buffer_update_barrier(&self) -> EngineResult<()> {
        self.require_ssbo()?;
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::BUFFER_UPDATE_BARRIER_BIT);
        }

        self.check_gl_error()
    }


    pub(crate) fn all_memory_barriers(&self) -> EngineResult<()> {
        self.require_ssbo()?;
        self.check_gl_error()?;

        unsafe {
            self.gl.memory_barrier(glow::ALL_BARRIER_BITS);
        }

        self.check_gl_error()
    }


    pub(crate) fn create_material(&mut self, shader: ShaderId) -> EngineResult<MaterialId> {
        if self.shaders.get(shader).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let material = Material::new(shader);

        Ok(self.materials.insert(material))
    }


    pub(crate) fn clone_material(&mut self, id: MaterialId) -> EngineResult<MaterialId> {
        let material = self.materials.get(id).ok_or(EngineError::InvalidGraphicsResource)?.clone();

        Ok(self.materials.insert(material))
    }


    pub(crate) fn delete_material(&mut self, id: MaterialId) -> EngineResult<()> {
        self.materials.remove(id).ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(())
    }


    pub(crate) fn set_material_uniform(&mut self, id: MaterialId, name: &str, value: UniformValue) -> EngineResult<()> {
        let shader_id = self.materials.get(id).ok_or(EngineError::InvalidGraphicsResource)?.shader();

        let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

        shader.validate_uniform_value(&self.gl, name, &value)?;

        let material = self.materials.get_mut(id).ok_or(EngineError::InvalidGraphicsResource)?;

        material.set_uniform(name, value);

        Ok(())
    }
    

    pub(crate) fn material_uniform(&self, id: MaterialId, name: &str) -> EngineResult<Option<UniformValue>> {
        let material = self.materials.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.uniform(name).copied())
    }


    pub(crate) fn set_material_render_state(&mut self, id: MaterialId, state: RenderState) -> EngineResult<()> {
        let material = self.materials.get_mut(id).ok_or(EngineError::InvalidGraphicsResource)?;

        material.set_render_state(state);

        Ok(())
    }


    pub(crate) fn material_render_state(&self, id: MaterialId) -> EngineResult<RenderState> {
        let material = self.materials.get(id).ok_or(EngineError::InvalidGraphicsResource)?;

        Ok(material.render_state())
    }


    pub(crate) fn apply_material(&mut self, id: MaterialId) -> EngineResult<ShaderId> {
        let material = self.materials.get(id).ok_or(EngineError::InvalidGraphicsResource)?;
        let shader_id = material.shader();
        let state = material.render_state();

        let uniforms: Vec<(String, UniformValue)> = material.uniforms().iter().map(|(name, value)| {
            (name.clone(), *value)
        }).collect();

        {
            let shader = self.shaders.get_mut(shader_id).ok_or(EngineError::InvalidGraphicsResource)?;

            for (name, value) in &uniforms {
                shader.validate_uniform_value(&self.gl, name, value)?;
            }
        }

        self.bind_shader(shader_id)?;
        self.set_render_state(state);

        for (name, value) in uniforms {
            self.set_uniform(shader_id, &name, value)?;
        }

        Ok(shader_id)
    }


    pub(crate) fn draw_mesh_with_material(&mut self, mesh: MeshId, material: MaterialId) -> EngineResult<()> {
        if self.meshes.get(mesh).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let shader = self.apply_material(material)?;

        self.draw_mesh(mesh, shader)
    }


    pub(crate) fn draw_triangles_with_material(&mut self, array: VertexArrayId, material: MaterialId) -> EngineResult<()> {
        if self.vertex_arrays.get(array).is_none() {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let shader = self.apply_material(material)?;

        self.draw_triangles(array, shader)
    }
}