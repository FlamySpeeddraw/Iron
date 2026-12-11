use std::path::Path;

use glow::HasContext;

use crate::{error::{EngineError, EngineResult}, graphics::{debug::DebugOutput, index_buffer::IndexBuffer, mesh::{Mesh, MeshId, MeshResource}, render_state::RenderState, resource::{RendererId, ResourceStorage}, shader::ShaderResource, shader_reflection::UniformInfo, uniform::UniformValue, uniform_array::UniformArray, vertex_array::{VertexArray, VertexArrayId, VertexArrayResource, VertexLayout}, vertex_buffer::{BufferUsage, VertexBuffer, VertexBufferId, VertexBufferResource}}};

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
    meshes: ResourceStorage<Mesh, MeshResource>
}


impl Renderer {
    pub(crate) fn new(mut gl: glow::Context, clear_color: [f32; 4], debug_enabled: bool) -> Self {
        let owner = RendererId::new();
        let debug = DebugOutput::new(&mut gl, debug_enabled);
        let render_state = RenderState::default();

        render_state.apply(&gl, None);
        
        Self { gl, debug, clear_color, shaders: ResourceStorage::new(owner), vertex_buffers: ResourceStorage::new(owner), vertex_arrays: ResourceStorage::new(owner), meshes: ResourceStorage::new(owner), render_state, active_shader: None }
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


    pub(crate) fn begin_frame(&self, width: i32, height: i32) {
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

        for shader in self.shaders.drain() {
            shader.destroy(&self.gl);
        }

        self.debug.check_errors(&self.gl, "Renderer shutdown");
        self.debug.shutdown(&self.gl);
    }


    pub(crate) fn draw_triangles(&mut self, array_id: VertexArrayId, shader_id: ShaderId) -> EngineResult<()> {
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
}