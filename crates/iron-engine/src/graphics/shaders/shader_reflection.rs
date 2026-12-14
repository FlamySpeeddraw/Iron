use glow::HasContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniformType {
    Bool,
    Int,
    UInt,
    Float,
    Vec2,
    Vec3,
    Vec4,
    IVec2,
    IVec3,
    IVec4,
    UVec2,
    UVec3,
    UVec4,
    BVec2,
    BVec3,
    BVec4,
    Mat2,
    Mat3,
    Mat4,
    Sampler1D,
    Sampler2D,
    Sampler3D,
    SamplerCube,
    Sampler1DArray,
    Sampler2DArray,
    Sampler1DShadow,
    Sampler2DShadow,
    SamplerCubeShadow,
    Unknown(u32),
}

impl UniformType {
    pub(crate) fn from_gl(value: u32) -> Self {
        match value {
            glow::BOOL => Self::Bool,

            glow::INT => Self::Int,
            glow::UNSIGNED_INT => Self::UInt,
            glow::FLOAT => Self::Float,

            glow::FLOAT_VEC2 => Self::Vec2,
            glow::FLOAT_VEC3 => Self::Vec3,
            glow::FLOAT_VEC4 => Self::Vec4,

            glow::INT_VEC2 => Self::IVec2,
            glow::INT_VEC3 => Self::IVec3,
            glow::INT_VEC4 => Self::IVec4,

            glow::UNSIGNED_INT_VEC2 => Self::UVec2,
            glow::UNSIGNED_INT_VEC3 => Self::UVec3,
            glow::UNSIGNED_INT_VEC4 => Self::UVec4,

            glow::BOOL_VEC2 => Self::BVec2,
            glow::BOOL_VEC3 => Self::BVec3,
            glow::BOOL_VEC4 => Self::BVec4,

            glow::FLOAT_MAT2 => Self::Mat2,
            glow::FLOAT_MAT3 => Self::Mat3,
            glow::FLOAT_MAT4 => Self::Mat4,

            glow::SAMPLER_1D => Self::Sampler1D,
            glow::SAMPLER_2D => Self::Sampler2D,
            glow::SAMPLER_3D => Self::Sampler3D,
            glow::SAMPLER_CUBE => Self::SamplerCube,

            glow::SAMPLER_1D_ARRAY => Self::Sampler1DArray,

            glow::SAMPLER_2D_ARRAY => Self::Sampler2DArray,

            glow::SAMPLER_1D_SHADOW => Self::Sampler1DShadow,

            glow::SAMPLER_2D_SHADOW => Self::Sampler2DShadow,

            glow::SAMPLER_CUBE_SHADOW => Self::SamplerCubeShadow,

            _ => Self::Unknown(value),
        }
    }

    pub fn is_sampler(self) -> bool {
        matches!(
            self,
            Self::Sampler1D
                | Self::Sampler2D
                | Self::Sampler3D
                | Self::SamplerCube
                | Self::Sampler1DArray
                | Self::Sampler2DArray
                | Self::Sampler1DShadow
                | Self::Sampler2DShadow
                | Self::SamplerCubeShadow
        )
    }

    pub fn accepts(self, received: Self) -> bool {
        self == received || (self.is_sampler() && received == Self::Int)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformInfo {
    pub name: String,
    pub uniform_type: UniformType,
    pub array_size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformBlockInfo {
    pub name: String,
    pub index: u32,
    pub size: usize,
}

pub(crate) struct ShaderReflection {
    uniforms: Vec<UniformInfo>,
    uniform_blocks: Vec<UniformBlockInfo>,
}

impl ShaderReflection {
    pub(crate) fn new(gl: &glow::Context, program: glow::NativeProgram) -> Self {
        let mut uniforms = Vec::new();

        unsafe {
            let count = gl.get_active_uniforms(program);

            for index in 0..count {
                if let Some(uniform) = gl.get_active_uniform(program, index) {
                    uniforms.push(UniformInfo {
                        name: uniform.name,
                        uniform_type: UniformType::from_gl(uniform.utype),
                        array_size: uniform.size as usize,
                    });
                }
            }
        }

        uniforms.sort_by(|a, b| a.name.cmp(&b.name));

        let uniform_blocks = Self::reflect_uniform_blocks(gl, program);

        Self {
            uniforms,
            uniform_blocks,
        }
    }

    pub(crate) fn uniforms(&self) -> &[UniformInfo] {
        &self.uniforms
    }

    pub(crate) fn uniform(&self, name: &str) -> Option<&UniformInfo> {
        if let Ok(index) = self
            .uniforms
            .binary_search_by(|uniform| uniform.name.as_str().cmp(name))
        {
            return Some(&self.uniforms[index]);
        }

        self.uniforms
            .iter()
            .find(|uniform| Self::matches_array_element(uniform, name))
    }

    fn matches_array_element(uniform: &UniformInfo, name: &str) -> bool {
        let Some((prefix, suffix)) = uniform.name.split_once("[0]") else {
            return false;
        };

        if suffix.is_empty() && name == prefix {
            return true;
        }

        let Some(rest) = name.strip_prefix(prefix) else {
            return false;
        };

        let Some(rest) = rest.strip_prefix('[') else {
            return false;
        };

        let Some((index, remaining)) = rest.split_once(']') else {
            return false;
        };

        if remaining != suffix {
            return false;
        }

        if index.is_empty() || !index.bytes().all(|c| c.is_ascii_digit()) {
            return false;
        }

        let Ok(index) = index.parse::<usize>() else {
            return false;
        };

        index < uniform.array_size
    }

    pub(crate) fn uniform_array(&self, name: &str) -> Option<(&UniformInfo, usize)> {
        self.uniforms.iter().find_map(|uniform| {
            let base_name = uniform.name.strip_suffix("[0]")?;

            if base_name.contains('.') || base_name.contains('[') || base_name.contains(']') {
                return None;
            }

            let offset = Self::array_offset(base_name, name)?;

            Some((uniform, offset))
        })
    }

    fn array_offset(base_name: &str, name: &str) -> Option<usize> {
        if name == base_name {
            return Some(0);
        }

        let index = name
            .strip_prefix(base_name)?
            .strip_prefix('[')?
            .strip_suffix(']')?;

        if index.is_empty() || !index.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }

        index.parse::<usize>().ok()
    }

    fn reflect_uniform_blocks(
        gl: &glow::Context,
        program: glow::NativeProgram,
    ) -> Vec<UniformBlockInfo> {
        let mut blocks = Vec::new();

        unsafe {
            let count = gl.get_program_parameter_i32(program, glow::ACTIVE_UNIFORM_BLOCKS) as u32;

            for index in 0..count {
                let name = gl.get_active_uniform_block_name(program, index);
                let size = gl.get_active_uniform_block_parameter_i32(
                    program,
                    index,
                    glow::UNIFORM_BLOCK_DATA_SIZE,
                );

                blocks.push(UniformBlockInfo {
                    name,
                    index,
                    size: size as usize,
                });
            }
        }

        blocks.sort_by(|a, b| a.name.cmp(&b.name));

        blocks
    }

    pub(crate) fn uniform_blocks(&self) -> &[UniformBlockInfo] {
        &self.uniform_blocks
    }

    pub(crate) fn uniform_block(&self, name: &str) -> Option<&UniformBlockInfo> {
        let index = self
            .uniform_blocks
            .binary_search_by(|block| block.name.as_str().cmp(name))
            .ok()?;

        Some(&self.uniform_blocks[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_type_conversion() {
        assert_eq!(UniformType::from_gl(glow::FLOAT), UniformType::Float);
    }

    #[test]
    fn vector_type_conversion() {
        assert_eq!(UniformType::from_gl(glow::FLOAT_VEC3), UniformType::Vec3);
    }

    #[test]
    fn matrix_type_conversion() {
        assert_eq!(UniformType::from_gl(glow::FLOAT_MAT4), UniformType::Mat4);
    }

    #[test]
    fn unknown_type_conversion() {
        assert_eq!(
            UniformType::from_gl(u32::MAX),
            UniformType::Unknown(u32::MAX)
        );
    }

    #[test]
    fn matching_types_are_accepted() {
        assert!(UniformType::Vec3.accepts(UniformType::Vec3));
    }

    #[test]
    fn mismatching_types_are_rejected() {
        assert!(!UniformType::Vec3.accepts(UniformType::Float));
    }

    #[test]
    fn sampler_accepts_integer() {
        assert!(UniformType::Sampler2D.accepts(UniformType::Int));
    }

    #[test]
    fn sampler_rejects_float() {
        assert!(!UniformType::Sampler2D.accepts(UniformType::Float));
    }

    #[test]
    fn array_element_lookup() {
        let reflection = ShaderReflection {
            uniforms: vec![UniformInfo {
                name: "uLights[0]".into(),
                uniform_type: UniformType::Vec3,
                array_size: 4,
            }],
            uniform_blocks: Vec::new(),
        };

        assert!(reflection.uniform("uLights").is_some());
        assert!(reflection.uniform("uLights[0]").is_some());
        assert!(reflection.uniform("uLights[3]").is_some());

        assert!(reflection.uniform("uLights[4]").is_none());
        assert!(reflection.uniform("uLights[-1]").is_none());
        assert!(reflection.uniform("uLights[]").is_none());
    }

    #[test]
    fn structured_array_lookup() {
        let reflection = ShaderReflection {
            uniforms: vec![UniformInfo {
                name: "uLights[0].position".into(),
                uniform_type: UniformType::Vec3,
                array_size: 4,
            }],
            uniform_blocks: Vec::new(),
        };

        assert!(reflection.uniform("uLights[2].position").is_some());
        assert!(reflection.uniform("uLights[4].position").is_none());
        assert!(reflection.uniform("uLights[2].color").is_none());
    }

    #[test]
    fn scalar_uniform_lookup() {
        let reflection = ShaderReflection {
            uniforms: vec![UniformInfo {
                name: "uTime".into(),
                uniform_type: UniformType::Float,
                array_size: 1,
            }],
            uniform_blocks: Vec::new(),
        };

        assert!(reflection.uniform("uTime").is_some());
        assert!(reflection.uniform("uUnknown").is_none());
    }

    #[test]
    fn binary_search_uniform_lookup() {
        let reflection = ShaderReflection {
            uniforms: vec![
                UniformInfo {
                    name: "uColor".into(),
                    uniform_type: UniformType::Vec4,
                    array_size: 1,
                },
                UniformInfo {
                    name: "uModel".into(),
                    uniform_type: UniformType::Mat4,
                    array_size: 1,
                },
                UniformInfo {
                    name: "uTime".into(),
                    uniform_type: UniformType::Float,
                    array_size: 1,
                },
            ],
            uniform_blocks: Vec::new(),
        };

        assert_eq!(
            reflection.uniform("uColor").unwrap().uniform_type,
            UniformType::Vec4
        );
        assert_eq!(
            reflection.uniform("uModel").unwrap().uniform_type,
            UniformType::Mat4
        );
        assert_eq!(
            reflection.uniform("uTime").unwrap().uniform_type,
            UniformType::Float
        );
        assert!(reflection.uniform("uUnknown").is_none());
    }

    #[test]
    fn empty_reflection_lookup() {
        let reflection = ShaderReflection {
            uniforms: Vec::new(),
            uniform_blocks: Vec::new(),
        };

        assert!(reflection.uniform("uColor").is_none());
    }

    #[test]
    fn array_base_offset() {
        assert_eq!(
            ShaderReflection::array_offset("uColors", "uColors"),
            Some(0)
        );
    }

    #[test]
    fn array_indexed_offset() {
        assert_eq!(
            ShaderReflection::array_offset("uColors", "uColors[3]"),
            Some(3)
        );
    }

    #[test]
    fn negative_array_offset() {
        assert_eq!(
            ShaderReflection::array_offset("uColors", "uColors[-1]"),
            None
        );
    }

    #[test]
    fn invalid_array_name() {
        assert_eq!(
            ShaderReflection::array_offset("uColors", "uColorsOther[2]"),
            None
        );
    }

    #[test]
    fn nested_array_offset() {
        assert_eq!(
            ShaderReflection::array_offset("uColors", "uColors[1][2]"),
            None
        );
    }

    #[test]
    fn single_element_array() {
        let reflection = ShaderReflection {
            uniforms: vec![UniformInfo {
                name: "uWeights[0]".into(),
                uniform_type: UniformType::Float,
                array_size: 1,
            }],
            uniform_blocks: Vec::new(),
        };

        let (info, offset) = reflection.uniform_array("uWeights").unwrap();

        assert_eq!(info.array_size, 1);
        assert_eq!(offset, 0);
    }

    #[test]
    fn scalar_is_not_an_array() {
        let reflection = ShaderReflection {
            uniforms: vec![UniformInfo {
                name: "uTime".into(),
                uniform_type: UniformType::Float,
                array_size: 1,
            }],
            uniform_blocks: Vec::new(),
        };

        assert!(reflection.uniform_array("uTime").is_none());
    }

    #[test]
    fn structured_array_is_not_supported() {
        let reflection = ShaderReflection {
            uniforms: vec![UniformInfo {
                name: "uLights[0].position".into(),
                uniform_type: UniformType::Vec3,
                array_size: 4,
            }],
            uniform_blocks: Vec::new(),
        };

        assert!(reflection.uniform_array("uLights[0].position").is_none());
    }
}
