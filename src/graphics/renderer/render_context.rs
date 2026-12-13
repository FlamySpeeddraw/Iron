
use std::path::Path;

use glfw::{
    Context,
    PWindow,
};

use crate::{
    error::EngineResult,

    graphics::{
        buffers::{
            BufferUsage,
            VertexBufferId,
            UniformBufferId,
            ShaderStorageBufferId,
        },

        geometry::{
            VertexArrayId,
            VertexLayout,
            MeshId,
        },

        shaders::{
            ShaderId,
            UniformValue,
            UniformArray,
            UniformInfo,
            UniformBlockInfo,
        },

        materials::MaterialId,
    },
};

use super::{
    renderer::Renderer,
    capabilities::GraphicsCapabilities,
    render_state::RenderState,
};


pub struct RenderContext<'a> {
    window: &'a mut PWindow,
    renderer: &'a mut Renderer,
}


impl<'a> RenderContext<'a> {
    pub(crate) fn new(window: &'a mut PWindow, renderer: &'a mut Renderer) -> Self {
        let mut context = Self { window, renderer };

        context.ensure_current();

        context
    }


    fn ensure_current(&mut self) {
        if !self.window.is_current() {
            self.window.make_current();
        }
    }


    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.renderer.set_clear_color(r, g, b, a);
    }


    pub fn clear_color(&self) -> [f32; 4] {
        self.renderer.clear_color()
    }


    pub fn clear(&mut self) {
        self.ensure_current();

        self.renderer.clear();
    }


    pub fn framebuffer_size(&self) -> (i32, i32) {
        self.window.get_framebuffer_size()
    }


    pub fn aspect_ratio(&self) -> f32 {
        let (width, height) = self.framebuffer_size();

        if width <= 0 || height <= 0 {
            return 1.0;
        }

        width as f32 / height as f32
    }


    pub fn set_viewport(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.ensure_current();

        self.renderer.set_viewport(x, y, width, height);
    }


    pub fn create_shader(&mut self, vertex_source: &str, fragment_source: &str) -> EngineResult<ShaderId> {
        self.ensure_current();

        self.renderer.create_shader(vertex_source, fragment_source)
    }


    pub fn create_shader_from_files(&mut self, vertex_path: impl AsRef<Path>, fragment_path: impl AsRef<Path>) -> EngineResult<ShaderId> {
        self.ensure_current();

        self.renderer.create_shader_from_files(vertex_path.as_ref(), fragment_path.as_ref())
    }


    pub fn bind_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_shader(id)
    }


    pub fn unbind_shader(&mut self) {
        self.ensure_current();

        self.renderer.unbind_shader();
    }


    pub fn delete_shader(&mut self, id: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_shader(id)
    }


    pub fn create_vertex_buffer(&mut self, data: &[f32], usage: BufferUsage) -> EngineResult<VertexBufferId> {
        self.ensure_current();

        self.renderer.create_vertex_buffer(data, usage)
    }


    pub fn delete_vertex_buffer(&mut self, id: VertexBufferId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_vertex_buffer(id)
    }


    pub fn create_vertex_array(&mut self, buffer: VertexBufferId, layout: &VertexLayout) -> EngineResult<VertexArrayId> {
        self.ensure_current();

        self.renderer.create_vertex_array(buffer, layout)
    }


    pub fn delete_vertex_array(&mut self, id: VertexArrayId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_vertex_array(id)
    }


    pub fn draw_triangles(&mut self, array: VertexArrayId, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.draw_triangles(array, shader)
    }


    pub fn create_mesh(&mut self, vertices: &[f32], indices: &[u32], layout: &VertexLayout) -> EngineResult<MeshId> {
        self.create_mesh_with_usage(vertices, indices, layout, BufferUsage::Static)
    }


    pub fn create_mesh_with_usage(&mut self, vertices: &[f32], indices: &[u32], layout: &VertexLayout, usage: BufferUsage) -> EngineResult<MeshId> {
        self.ensure_current();

        self.renderer.create_mesh(vertices, indices, layout, usage)
    }


    pub fn draw_mesh(&mut self, mesh: MeshId, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.draw_mesh(mesh, shader)
    }


    pub fn delete_mesh(&mut self, id: MeshId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_mesh(id)
    }


    pub fn render_state(&self) -> RenderState {
        self.renderer.render_state()
    }


    pub fn set_render_state(&mut self, state: RenderState) {
        self.ensure_current();

        self.renderer.set_render_state(state);
    }

    
    pub fn reset_render_state(&mut self) {
        self.ensure_current();

        self.renderer.reset_render_state();
    }


    pub fn has_uniform(&mut self, shader: ShaderId, name: &str) -> EngineResult<bool> {
        self.ensure_current();

        self.renderer.has_uniform(shader, name)
    }


    pub fn set_uniform(&mut self, shader: ShaderId, name: &str, value: UniformValue) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_uniform(shader, name, value)
    }


    pub fn set_uniform_bool(&mut self, shader: ShaderId, name: &str, value: bool) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Bool(value))
    }


    pub fn set_uniform_int(&mut self, shader: ShaderId, name: &str, value: i32) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Int(value))
    }


    pub fn set_uniform_uint(&mut self, shader: ShaderId, name: &str, value: u32) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::UInt(value))
    }


    pub fn set_uniform_float(&mut self, shader: ShaderId, name: &str, value: f32) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Float(value))
    }


    pub fn set_uniform_vec2(&mut self, shader: ShaderId, name: &str, value: [f32; 2]) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Vec2(value))
    }


    pub fn set_uniform_vec3(&mut self, shader: ShaderId, name: &str, value: [f32; 3]) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Vec3(value))
    }


    pub fn set_uniform_vec4(&mut self, shader: ShaderId, name: &str, value: [f32; 4]) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Vec4(value))
    }


    pub fn set_uniform_mat2(&mut self, shader: ShaderId, name: &str, value: [f32; 4]) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Mat2(value))
    }


    pub fn set_uniform_mat3(&mut self, shader: ShaderId, name: &str, value: [f32; 9]) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Mat3(value))
    }


    pub fn set_uniform_mat4(&mut self, shader: ShaderId, name: &str, value: [f32; 16]) -> EngineResult<()> {
        self.set_uniform(shader, name, UniformValue::Mat4(value))
    }


    pub fn shader_uniforms(&self, shader: ShaderId) -> EngineResult<Vec<UniformInfo>> {
        self.renderer.shader_uniforms(shader)
    }


    pub fn shader_uniform_info(&self, shader: ShaderId, name: &str) -> EngineResult<Option<UniformInfo>> {
        self.renderer.shader_uniform_info(shader, name)
    }


    fn set_uniform_array(&mut self, shader: ShaderId, name: &str, values: UniformArray<'_>) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_uniform_array(shader, name, values)
    }


    pub fn set_uniform_bool_array(&mut self, shader: ShaderId, name: &str, values: &[bool]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Bool(values))
    }


    pub fn set_uniform_int_array(&mut self, shader: ShaderId, name: &str, values: &[i32]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Int(values))
    }


    pub fn set_uniform_uint_array(&mut self, shader: ShaderId, name: &str, values: &[u32]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::UInt(values))
    }


    pub fn set_uniform_float_array(&mut self, shader: ShaderId, name: &str, values: &[f32]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Float(values))
    }


    pub fn set_uniform_vec2_array(&mut self, shader: ShaderId, name: &str, values: &[[f32; 2]]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Vec2(values))
    }


    pub fn set_uniform_vec3_array(&mut self, shader: ShaderId, name: &str, values: &[[f32; 3]]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Vec3(values))
    }


    pub fn set_uniform_vec4_array(&mut self, shader: ShaderId, name: &str, values: &[[f32; 4]]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Vec4(values))
    }


    pub fn set_uniform_mat2_array(&mut self, shader: ShaderId, name: &str, values: &[[f32; 4]]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Mat2(values))
    }


    pub fn set_uniform_mat3_array(&mut self, shader: ShaderId, name: &str, values: &[[f32; 9]]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Mat3(values))
    }


    pub fn set_uniform_mat4_array(&mut self, shader: ShaderId, name: &str, values: &[[f32; 16]]) -> EngineResult<()> {
        self.set_uniform_array(shader, name, UniformArray::Mat4(values))
    }


    pub fn max_uniform_block_size(&self) -> usize {
        self.renderer.max_uniform_block_size()
    }


    pub fn max_uniform_buffer_bindings(&self) -> u32 {
        self.renderer.max_uniform_buffer_bindings()
    }


    pub fn create_uniform_buffer(&mut self, size: usize, usage: BufferUsage) -> EngineResult<UniformBufferId> {
        self.ensure_current();

        self.renderer.create_uniform_buffer(size, usage)
    }


    pub fn update_uniform_buffer(&mut self, id: UniformBufferId, offset: usize, data: &[u8]) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.update_uniform_buffer(id, offset, data)
    }


    pub fn update_uniform_buffer_f32(&mut self, id: UniformBufferId, offset: usize, data: &[f32]) -> EngineResult<()> {
        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const u8, std::mem::size_of_val(data))
        };

        self.update_uniform_buffer(id, offset, bytes)
    }


    pub fn bind_uniform_buffer(&mut self, id: UniformBufferId, binding: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_uniform_buffer(id, binding)
    }


    pub fn unbind_uniform_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_uniform_buffer(binding)
    }


    pub fn delete_uniform_buffer(&mut self, id: UniformBufferId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_uniform_buffer(id)
    }


    pub fn shader_uniform_blocks(&self, shader: ShaderId) -> EngineResult<&[UniformBlockInfo]> {
        self.renderer.shader_uniform_blocks(shader)
    }


    pub fn bind_uniform_block(&mut self, shader: ShaderId, name: &str, binding: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_uniform_block(shader, name, binding)
    }


    pub fn set_shader_hot_reload(&mut self, shader: ShaderId, enabled: bool) -> EngineResult<()> {
        self.renderer.set_shader_hot_reload(shader, enabled)
    }


    pub fn reload_shader(&mut self, shader: ShaderId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.reload_shader(shader, true)?;

        Ok(())
    }


    pub fn capabilities(&self) -> &GraphicsCapabilities {
        self.renderer.capabilities()
    }


    pub fn create_shader_storage_buffer(&mut self, size: usize, usage: BufferUsage) -> EngineResult<ShaderStorageBufferId> {
        self.ensure_current();

        self.renderer.create_shader_storage_buffer(size, usage)
    }


    pub fn update_shader_storage_buffer(&mut self, id: ShaderStorageBufferId, offset: usize, data: &[u8]) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.update_shader_storage_buffer(id, offset, data)
    }


    pub fn update_shader_storage_buffer_f32(&mut self, id: ShaderStorageBufferId, offset: usize, data: &[f32]) -> EngineResult<()> {
        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const u8, std::mem::size_of_val(data))
        };

        self.update_shader_storage_buffer(id, offset, bytes)
    }


    pub fn read_shader_storage_buffer(&mut self, id: ShaderStorageBufferId, offset: usize, data: &mut [u8]) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.read_shader_storage_buffer(id, offset, data)
    }


    pub fn read_shader_storage_buffer_f32(&mut self, id: ShaderStorageBufferId, offset: usize, data: &mut [f32]) -> EngineResult<()> {
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(data.as_mut_ptr() as *mut u8, std::mem::size_of_val(data))
        };

        self.read_shader_storage_buffer(id, offset, bytes)
    }


    pub fn bind_shader_storage_buffer(&mut self, id: ShaderStorageBufferId, binding: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.bind_shader_storage_buffer(id, binding)
    }


    pub fn unbind_shader_storage_buffer(&mut self, binding: u32) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.unbind_shader_storage_buffer(binding)
    }


    pub fn delete_shader_storage_buffer(&mut self, id: ShaderStorageBufferId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_shader_storage_buffer(id)
    }


    pub fn shader_storage_barrier(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.shader_storage_barrier()
    }


    pub fn buffer_update_barrier(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.buffer_update_barrier()
    }


    pub fn all_memory_barriers(&mut self) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.all_memory_barriers()
    }


    pub fn create_material(&mut self, shader: ShaderId) -> EngineResult<MaterialId> {
        self.renderer.create_material(shader)
    }


    pub fn clone_material(&mut self, id: MaterialId) -> EngineResult<MaterialId> {
        self.renderer.clone_material(id)
    }


    pub fn delete_material(&mut self, id: MaterialId) -> EngineResult<()> {
        self.renderer.delete_material(id)
    }


    pub fn material_uniform(&self, id: MaterialId, name: &str) -> EngineResult<Option<UniformValue>> {
        self.renderer.material_uniform(id, name)
    }


    pub fn set_material_uniform(&mut self, id: MaterialId, name: &str, value: UniformValue) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.set_material_uniform(id, name, value)
    }


    pub fn set_material_bool(&mut self, id: MaterialId, name: &str, value: bool) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Bool(value))
    }


    pub fn set_material_int(&mut self, id: MaterialId, name: &str, value: i32) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Int(value))
    }


    pub fn set_material_uint(&mut self, id: MaterialId, name: &str, value: u32) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::UInt(value))
    }


    pub fn set_material_float(&mut self, id: MaterialId, name: &str, value: f32) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Float(value))
    }


    pub fn set_material_vec2(&mut self, id: MaterialId, name: &str, value: [f32; 2]) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Vec2(value))
    }


    pub fn set_material_vec3(&mut self, id: MaterialId, name: &str, value: [f32; 3]) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Vec3(value))
    }


    pub fn set_material_vec4(&mut self, id: MaterialId, name: &str, value: [f32; 4]) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Vec4(value))
    }


    pub fn set_material_mat2(&mut self, id: MaterialId, name: &str, value: [f32; 4]) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Mat2(value))
    }


    pub fn set_material_mat3(&mut self, id: MaterialId, name: &str, value: [f32; 9]) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Mat3(value))
    }


    pub fn set_material_mat4(&mut self, id: MaterialId, name: &str, value: [f32; 16]) -> EngineResult<()> {
        self.set_material_uniform(id, name, UniformValue::Mat4(value))
    }


    pub fn material_render_state(&self, id: MaterialId) -> EngineResult<RenderState> {
        self.renderer.material_render_state(id)
    }


    pub fn set_material_render_state(&mut self, id: MaterialId, state: RenderState) -> EngineResult<()> {
        self.renderer.set_material_render_state(id, state)
    }


    pub fn apply_material(&mut self, id: MaterialId) -> EngineResult<ShaderId> {
        self.ensure_current();
        self.renderer.apply_material(id)
    }


    pub fn draw_mesh_with_material(&mut self, mesh: MeshId, material: MaterialId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_mesh_with_material(mesh, material)
    }


    pub fn draw_triangles_with_material(&mut self, array: VertexArrayId, material: MaterialId) -> EngineResult<()> {
        self.ensure_current();
        self.renderer.draw_triangles_with_material(array, material)
    }
}
