use std::{collections::HashMap, path::Path};

use glow::HasContext;

use crate::{
    error::{EngineError, EngineResult},
    graphics::resources::ResourceId,
};

use super::{
    shader_reflection::{ShaderReflection, UniformBlockInfo, UniformInfo, UniformType},
    shader_source::{ShaderFiles, ShaderSources},
    uniform::UniformValue,
    uniform_array::UniformArray,
};

pub enum ShaderResource {}

pub type ShaderId = ResourceId<ShaderResource>;

#[derive(Debug, Clone)]
struct CachedUniform {
    uniform_type: UniformType,
    location: Option<glow::NativeUniformLocation>,
}

pub(crate) struct Shader {
    program: glow::NativeProgram,
    reflection: ShaderReflection,
    uniform_cache: HashMap<String, CachedUniform>,
    uniform_values: HashMap<glow::NativeUniformLocation, UniformValue>,
    uniform_block_bindings: HashMap<u32, u32>,
    files: Option<ShaderFiles>,
}

impl Shader {
    pub(crate) fn new(
        gl: &glow::Context,
        vertex_source: &str,
        fragment_source: &str,
    ) -> EngineResult<Self> {
        unsafe {
            let vertex = Self::compile(&gl, glow::VERTEX_SHADER, "Vertex", vertex_source)?;
            let fragment =
                match Self::compile(&gl, glow::FRAGMENT_SHADER, "fragment", fragment_source) {
                    Ok(shader) => shader,
                    Err(error) => {
                        gl.delete_shader(vertex);
                        return Err(error);
                    }
                };

            let program = match gl.create_program() {
                Ok(program) => program,
                Err(error) => {
                    gl.delete_shader(vertex);
                    gl.delete_shader(fragment);

                    return Err(EngineError::ShaderCreation(error));
                }
            };

            gl.attach_shader(program, vertex);
            gl.attach_shader(program, fragment);
            gl.link_program(program);

            let success = gl.get_program_link_status(program);
            let log = if !success {
                gl.get_program_info_log(program)
            } else {
                String::new()
            };

            gl.detach_shader(program, vertex);
            gl.detach_shader(program, fragment);

            gl.delete_shader(vertex);
            gl.delete_shader(fragment);

            if !success {
                gl.delete_program(program);

                return Err(EngineError::ShaderLinking(log));
            }

            let reflection = ShaderReflection::new(gl, program);

            Ok(Self {
                program,
                uniform_cache: HashMap::new(),
                reflection,
                uniform_values: HashMap::new(),
                uniform_block_bindings: HashMap::new(),
                files: None,
            })
        }
    }

    fn compile(
        gl: &glow::Context,
        shader_type: u32,
        stage: &'static str,
        source: &str,
    ) -> EngineResult<glow::NativeShader> {
        unsafe {
            let shader = gl
                .create_shader(shader_type)
                .map_err(EngineError::ShaderCreation)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);

            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);

                return Err(EngineError::ShaderCompilation { stage, log });
            }

            Ok(shader)
        }
    }

    pub(crate) fn bind(&self, gl: &glow::Context) {
        unsafe {
            gl.use_program(Some(self.program));
        }
    }

    pub(crate) fn from_files(
        gl: &glow::Context,
        vertex_path: &Path,
        fragment_path: &Path,
    ) -> EngineResult<Self> {
        let sources = ShaderFiles::read(vertex_path, fragment_path)?;
        let mut shader = Self::new(gl, &sources.vertex, &sources.fragment)?;

        shader.files = Some(ShaderFiles::new(vertex_path, fragment_path, sources));

        Ok(shader)
    }

    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
        }
    }

    fn validate_uniform_name(name: &str) -> EngineResult<()> {
        if name.is_empty() || name.contains('\0') {
            return Err(EngineError::InvalidUniformName);
        }

        Ok(())
    }

    pub(crate) fn uniforms(&self) -> &[UniformInfo] {
        self.reflection.uniforms()
    }

    pub(crate) fn uniform_info(&self, name: &str) -> EngineResult<Option<&UniformInfo>> {
        Self::validate_uniform_name(name)?;

        Ok(self.reflection.uniform(name))
    }

    fn cached_uniform(&mut self, gl: &glow::Context, name: &str) -> EngineResult<&CachedUniform> {
        Self::validate_uniform_name(name)?;

        if !self.uniform_cache.contains_key(name) {
            let info =
                self.reflection
                    .uniform(name)
                    .ok_or_else(|| EngineError::UniformNotFound {
                        name: name.to_owned(),
                    })?;

            let uniform_type = info.uniform_type;

            let location = unsafe { gl.get_uniform_location(self.program, name) };

            self.uniform_cache.insert(
                name.to_owned(),
                CachedUniform {
                    uniform_type,
                    location,
                },
            );
        }

        Ok(self
            .uniform_cache
            .get(name)
            .expect("Cached uniform is missing"))
    }

    pub(crate) fn has_uniform(&mut self, gl: &glow::Context, name: &str) -> EngineResult<bool> {
        match self.cached_uniform(gl, name) {
            Ok(uniform) => Ok(uniform.location.is_some()),

            Err(EngineError::UniformNotFound { .. }) => Ok(false),

            Err(error) => Err(error),
        }
    }

    pub(crate) fn prepare_uniform(
        &mut self,
        gl: &glow::Context,
        name: &str,
        value: &UniformValue,
    ) -> EngineResult<glow::NativeUniformLocation> {
        let uniform = self.cached_uniform(gl, name)?;

        let expected = uniform.uniform_type;
        let received = value.uniform_type();

        if !expected.accepts(received) {
            return Err(EngineError::UniformTypeMismatch {
                name: name.to_owned(),
                expected,
                received,
            });
        }

        uniform
            .location
            .clone()
            .ok_or_else(|| EngineError::UniformNotWritable {
                name: name.to_owned(),
            })
    }

    pub(crate) fn is_uniform_value_cached(
        &self,
        location: &glow::NativeUniformLocation,
        value: &UniformValue,
    ) -> bool {
        self.uniform_values
            .get(location)
            .is_some_and(|cached| cached.same_bits(value))
    }

    pub(crate) fn cache_uniform_value(
        &mut self,
        location: glow::NativeUniformLocation,
        value: UniformValue,
    ) {
        self.uniform_values.insert(location, value);
    }

    pub(crate) fn invalidate_uniform_values(&mut self) {
        self.uniform_values.clear();
    }

    pub(crate) fn prepare_uniform_array(
        &mut self,
        gl: &glow::Context,
        name: &str,
        values: &UniformArray<'_>,
    ) -> EngineResult<glow::NativeUniformLocation> {
        Self::validate_uniform_name(name)?;

        if values.is_empty() {
            return Err(EngineError::EmptyUniformArray);
        }

        let (info, offset) = self.reflection.uniform_array(name).ok_or_else(|| {
            if self.reflection.uniform(name).is_some() {
                EngineError::UniformNotArray {
                    name: name.to_owned(),
                }
            } else {
                EngineError::UniformNotFound {
                    name: name.to_owned(),
                }
            }
        })?;

        let expected = info.uniform_type;
        let received = values.uniform_type();

        if !expected.accepts(received) {
            return Err(EngineError::UniformTypeMismatch {
                name: name.to_owned(),
                expected,
                received,
            });
        }

        let capacity = info.array_size;
        let count = values.len();

        if offset >= capacity || count > capacity - offset || count > i32::MAX as usize {
            return Err(EngineError::UniformArrayOutOfBounds {
                name: name.to_owned(),
                offset,
                count,
                capacity,
            });
        }

        let uniform = self.cached_uniform(gl, name)?;

        uniform
            .location
            .clone()
            .ok_or_else(|| EngineError::UniformNotWritable {
                name: name.to_owned(),
            })
    }

    pub(crate) fn uniform_blocks(&self) -> &[UniformBlockInfo] {
        self.reflection.uniform_blocks()
    }

    pub(crate) fn uniform_block(&self, name: &str) -> Option<&UniformBlockInfo> {
        self.reflection.uniform_block(name)
    }

    pub(crate) fn uniform_block_binding(&self, index: u32) -> u32 {
        self.uniform_block_bindings
            .get(&index)
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn bind_uniform_block(
        &mut self,
        gl: &glow::Context,
        name: &str,
        binding: u32,
    ) -> EngineResult<()> {
        let block = self.reflection.uniform_block(name).ok_or_else(|| {
            EngineError::UniformBlockNotFound {
                name: name.to_owned(),
            }
        })?;

        let index = block.index;

        if self.uniform_block_binding(index) == binding {
            return Ok(());
        }

        unsafe {
            gl.uniform_block_binding(self.program, index, binding);

            let error = gl.get_error();

            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }
        }

        self.uniform_block_bindings.insert(index, binding);

        Ok(())
    }

    pub(crate) fn set_hot_reload(&mut self, enabled: bool) -> EngineResult<()> {
        let files = self
            .files
            .as_mut()
            .ok_or(EngineError::ShaderNotFileBacked)?;

        files.set_hot_reload(enabled);

        Ok(())
    }

    pub(crate) fn should_check_reload(&mut self) -> bool {
        self.files
            .as_mut()
            .is_some_and(|files| files.should_check())
    }

    pub(crate) fn reload_sources(&mut self, force: bool) -> EngineResult<Option<ShaderSources>> {
        let files = self
            .files
            .as_mut()
            .ok_or(EngineError::ShaderNotFileBacked)?;
        let sources = files.read_sources()?;

        if !force && !files.has_changed(&sources) {
            return Ok(None);
        }

        files.record_attempt(sources.clone());

        Ok(Some(sources))
    }

    pub(crate) fn restore_uniform_block_bindings(
        &mut self,
        gl: &glow::Context,
        previous: &Shader,
    ) -> EngineResult<()> {
        for block in previous.uniform_blocks() {
            if self.uniform_block(&block.name).is_none() {
                continue;
            }

            let binding = previous.uniform_block_binding(block.index);

            self.bind_uniform_block(gl, &block.name, binding)?;
        }

        Ok(())
    }

    pub(crate) fn replace_program(&mut self, mut replacement: Shader, gl: &glow::Context) {
        replacement.files = self.files.take();

        let previous = std::mem::replace(self, replacement);

        previous.destroy(gl);
    }

    pub(crate) fn validate_uniform_value(
        &mut self,
        gl: &glow::Context,
        name: &str,
        value: &UniformValue,
    ) -> EngineResult<()> {
        self.prepare_uniform(gl, name, value)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_uniform_name() {
        assert!(Shader::validate_uniform_name("uColor").is_ok());
    }

    #[test]
    fn empty_uniform_name() {
        assert!(matches!(
            Shader::validate_uniform_name(""),
            Err(EngineError::InvalidUniformName)
        ));
    }

    #[test]
    fn uniform_name_with_null_character() {
        assert!(matches!(
            Shader::validate_uniform_name("uColor\0"),
            Err(EngineError::InvalidUniformName)
        ));
    }

    #[test]
    fn structured_uniform_name() {
        assert!(Shader::validate_uniform_name("uLights[0].position").is_ok());
    }
}
