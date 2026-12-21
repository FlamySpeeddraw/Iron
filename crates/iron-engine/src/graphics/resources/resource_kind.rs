#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    VertexBuffer,
    IndexBuffer,
    UniformBuffer,
    ShaderStorageBuffer,
    InstanceBuffer,
    VertexArray,
    Mesh,
    Shader,
    ComputeShader,
    Texture,
    Cubemap,
    Sampler,
    Material,
    Model,
    Framebuffer,
    Renderbuffer,
    Pipeline,
    GpuHeap,
    GpuAllocation,
}

impl ResourceKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::VertexBuffer => "Vertex Buffer",
            Self::IndexBuffer => "Index Buffer",
            Self::UniformBuffer => "Uniform Buffer",
            Self::ShaderStorageBuffer => "Shader Storage Buffer",
            Self::InstanceBuffer => "Instance Buffer",
            Self::VertexArray => "Vertex Array",
            Self::Mesh => "Mesh",
            Self::Shader => "Shader",
            Self::ComputeShader => "Compute Shader",
            Self::Texture => "Texture",
            Self::Cubemap => "Cubemap",
            Self::Sampler => "Sampler",
            Self::Material => "Material",
            Self::Model => "Model",
            Self::Framebuffer => "Framebuffer",
            Self::Renderbuffer => "Renderbuffer",
            Self::Pipeline => "Pipeline",
            Self::GpuHeap => "GPU Heap",
            Self::GpuAllocation => "GPU Allocation",
        }
    }

    pub const fn is_buffer(self) -> bool {
        matches!(
            self,
            Self::VertexBuffer
                | Self::IndexBuffer
                | Self::UniformBuffer
                | Self::ShaderStorageBuffer
                | Self::InstanceBuffer
        )
    }

    pub const fn is_image(self) -> bool {
        matches!(self, Self::Texture | Self::Cubemap | Self::Renderbuffer)
    }

    pub const fn is_shader(self) -> bool {
        matches!(self, Self::Shader | Self::ComputeShader)
    }
}

impl std::fmt::Display for ResourceKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
