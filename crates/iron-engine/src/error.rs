use std::{fmt, path::PathBuf};

use crate::{CubemapFace, graphics::shaders::UniformType};

#[derive(Debug)]
pub enum EngineError {
    GlfwInit(glfw::InitError),
    WindowCreation {
        title: String,
        width: u32,
        height: u32,
    },
    OpenGlContextCreation,
    ShaderPreprocessing(String),
    UnsupportedShaderLanguage(crate::ShaderLanguage),
    ShaderCreation(String),
    ShaderCompilation {
        stage: &'static str,
        log: String,
    },
    ShaderLinking(String),
    BufferCreation(String),
    VertexArrayCreation(String),
    InvalidVertexBuffer,
    InvalidVertexLayout,
    InvalidGraphicsResource,
    ResourceBudgetExceeded(crate::ResourceBudgetError),
    InvalidGpuAllocation {
        size: usize,
        alignment: usize,
    },
    GpuHeapExhausted {
        size: usize,
        alignment: usize,
    },
    GpuAllocationOutOfBounds {
        offset: usize,
        size: usize,
        capacity: usize,
    },
    ShaderFileRead {
        path: PathBuf,
        source: std::io::Error,
    },
    ResourceInUse,
    OpenGlError(u32),
    InvalidIndexBuffer,
    InvalidIndexCount,
    IndexOutOfBounds {
        index: u32,
        vertex_count: usize,
    },
    UniformNotFound {
        name: String,
    },
    InvalidUniformName,
    UniformTypeMismatch {
        name: String,
        expected: UniformType,
        received: UniformType,
    },
    UniformNotWritable {
        name: String,
    },
    UniformNotArray {
        name: String,
    },
    EmptyUniformArray,
    UniformArrayOutOfBounds {
        name: String,
        offset: usize,
        count: usize,
        capacity: usize,
    },
    InvalidUniformBufferSize {
        size: usize,
        maximum: usize,
    },
    UniformBufferOutOfBounds {
        offset: usize,
        size: usize,
        capacity: usize,
    },
    InvalidUniformBindingPoint {
        binding: u32,
        maximum: u32,
    },
    UniformBlockNotFound {
        name: String,
    },
    UniformBufferTooSmall {
        required: usize,
        available: usize,
    },
    UniformBindingNotFound {
        binding: u32,
    },
    ShaderNotFileBacked,
    UnsupportedGraphicsFeature {
        feature: &'static str,
    },
    InvalidShaderStorageBufferSize {
        size: usize,
        maximum: usize,
    },
    ShaderStorageBufferOutOfBounds {
        offset: usize,
        size: usize,
        capacity: usize,
    },
    InvalidShaderStorageBindingPoint {
        binding: u32,
        maximum: u32,
    },
    TextureCreation(String),
    TextureImageLoad {
        path: std::path::PathBuf,
        source: image::ImageError,
    },
    InvalidTextureDimensions {
        width: u32,
        height: u32,
    },
    InvalidTextureDataSize {
        expected: usize,
        received: usize,
    },
    InvalidTextureConfig,
    InvalidTextureUnit {
        unit: u32,
        maximum: u32,
    },
    TextureSizeOverflow,
    SamplerCreation(String),
    IncompatibleTextureSampler,
    MaterialTextureUnitConflict {
        unit: u32,
    },
    MaterialParameterConflict {
        name: String,
    },
    InvalidLightConfiguration,
    InvalidNormalMatrix,
    ModelLoad {
        path: std::path::PathBuf,
        source: tobj::LoadError,
    },
    InvalidModelData,
    AssetPath {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    AssetNotFound,
    AssetReferenceOverflow,
    AssetManagedResource,
    InvalidEntity,
    SceneHierarchyCycle,
    SceneCameraNotFound,
    InvalidSceneCameraTransform,
    InvalidSceneTransform,
    InvalidCubemapFaceData {
        face: CubemapFace,
        expected: usize,
        received: usize,
    },
    InvalidCubemapFaceDimensions {
        face: CubemapFace,
        expected: u32,
        width: u32,
        height: u32,
    },
    FramebufferCreation(String),
    RenderbufferCreation(String),
    IncompleteFramebuffer(u32),
    EmptyFramebuffer,
    DuplicateFramebufferAttachment,
    FramebufferAttachmentSizeMismatch,
    InvalidFramebufferDimensions {
        width: u32,
        height: u32,
    },
    TooManyColorAttachments {
        requested: usize,
        maximum: usize,
    },
    InvalidRenderTargetConfig,
    RenderTargetDestroyed,
    RenderTargetAlreadyBound,
    InvalidViewport,
    InvalidScissorRect,
    ViewportTooLarge,
    InstanceBufferCreation(String),
    InvalidInstanceCapacity,
    InvalidInstanceData,
    InstanceCapacityExceeded {
        requested: usize,
        capacity: usize,
    },
    InstanceAttributeConflict(u32),
    ComputeShaderCompilation(String),
    ComputeShaderLinking(String),
    ComputeShaderCreation(String),
    ComputeExecution(String),
    InvalidWorkgroupCount,
    InvalidComputeUniform(String),
    InvalidTextureFormat,
    InvalidFramebufferAttachmentFormat,
    ConflictingDepthAttachments,
    InvalidShadowMapConfig,
    InvalidShadowLightDirection,
    InvalidShadowCamera,
    ShadowMapDestroyed,
    ShadowMapAlreadyBound,
    InvalidPbrMaterialProperties,
    InvalidPbrTextureFormat,
    InvalidPbrNormalStrength,
    InvalidPbrTiling,
    InvalidIblConfig,
    IblEnvironmentDestroyed,
    PostProcessPassDestroyed,
    PostProcessFeedbackLoop,
    InvalidPostProcessInput,
    PingPongTargetsDestroyed,
    InvalidPingPongTargetsConfig,
    PostProcessPipelineDestroyed,
    InvalidPostProcessPipelineConfig,
    InvalidPostProcessPassIndex {
        index: usize,
    },
    InvalidHdrConfig,
    InvalidBloomConfig,
    BloomDestroyed,
    InvalidBloomInput,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GlfwInit(error) => {
                write!(f, "Unable to initialize GLFW: {:?}", error)
            }

            Self::WindowCreation {
                title,
                width,
                height,
            } => {
                write!(
                    f,
                    "Unable to create window '{}' ({}x{})",
                    title, width, height
                )
            }

            Self::OpenGlContextCreation => {
                write!(f, "Unable to initialize OpenGL context")
            }

            Self::ShaderPreprocessing(message) => {
                write!(f, "Shader preprocessing failed: {message}")
            }
            Self::UnsupportedShaderLanguage(language) => {
                write!(f, "Unsupported shader language: {language:?}")
            }
            Self::ShaderCreation(error) => {
                write!(f, "Unable to create shader: {}", error)
            }

            Self::ShaderCompilation { stage, log } => {
                write!(f, "{} shader compilation failed:\n{}", stage, log)
            }

            Self::ShaderLinking(log) => {
                write!(f, "Shader linking failed:\n{}", log)
            }

            Self::BufferCreation(error) => {
                write!(f, "Unable to create buffer: {}", error)
            }

            Self::VertexArrayCreation(error) => {
                write!(f, "Unable to create vertex array: {}", error)
            }

            Self::InvalidVertexBuffer => {
                write!(f, "Invalid vertex buffer")
            }

            Self::InvalidVertexLayout => {
                write!(f, "Invalid vertex layout")
            }

            Self::ResourceBudgetExceeded(error) => write!(f, "{error}"),
            Self::InvalidGpuAllocation { size, alignment } => write!(
                f,
                "Invalid GPU allocation of {size} bytes with alignment {alignment}"
            ),
            Self::GpuHeapExhausted { size, alignment } => write!(
                f,
                "No free GPU range of {size} bytes with alignment {alignment}"
            ),
            Self::GpuAllocationOutOfBounds {
                offset,
                size,
                capacity,
            } => write!(
                f,
                "GPU allocation range out of bounds: offset={offset}, size={size}, capacity={capacity}"
            ),
            Self::InvalidGraphicsResource => {
                write!(f, "Invalid graphics resource")
            }

            Self::ShaderFileRead { path, source } => {
                write!(
                    f,
                    "Unable to read shader file '{}': {}",
                    path.display(),
                    source
                )
            }

            Self::ResourceInUse => {
                write!(f, "Graphics resource is still in use")
            }

            Self::OpenGlError(code) => {
                write!(f, "OpenGL error: 0x{:04X}", code)
            }

            Self::InvalidIndexBuffer => {
                write!(f, "Invalid index buffer")
            }

            Self::InvalidIndexCount => {
                write!(f, "Triangle index count must be a multiple of 3")
            }

            Self::IndexOutOfBounds {
                index,
                vertex_count,
            } => {
                write!(
                    f,
                    "Index {} is out of bounds for {} vertices",
                    index, vertex_count
                )
            }

            Self::UniformNotFound { name } => {
                write!(f, "Uniform '{}' was not found or is inactive", name)
            }

            Self::InvalidUniformName => {
                write!(f, "Invalid uniform name")
            }

            Self::UniformTypeMismatch {
                name,
                expected,
                received,
            } => {
                write!(
                    f,
                    "Uniform type mismatch for '{}': expected {:?}, received {:?}",
                    name, expected, received
                )
            }

            Self::UniformNotWritable { name } => {
                write!(f, "Uniform '{}' has no writable location", name)
            }

            Self::UniformNotArray { name } => {
                write!(f, "Uniform '{}' is not a supported array", name)
            }

            Self::EmptyUniformArray => {
                write!(f, "Uniform array cannot be empty")
            }

            Self::UniformArrayOutOfBounds {
                name,
                offset,
                count,
                capacity,
            } => {
                write!(
                    f,
                    "Uniform array '{}' is out of bounds: offset {}, count {}, capacity {}",
                    name, offset, count, capacity
                )
            }

            Self::InvalidUniformBufferSize { size, maximum } => {
                write!(
                    f,
                    "Invalid uniform buffer size: {}, maximum {}",
                    size, maximum
                )
            }

            Self::UniformBufferOutOfBounds {
                offset,
                size,
                capacity,
            } => {
                write!(
                    f,
                    "Uniform buffer out of bounds: offset {}, size {}, capacity {}",
                    offset, size, capacity
                )
            }

            Self::InvalidUniformBindingPoint { binding, maximum } => {
                write!(
                    f,
                    "Invalid uniform binding point: {}, available binding points: {}",
                    binding, maximum
                )
            }

            Self::UniformBlockNotFound { name } => {
                write!(f, "Uniform block '{}' was not found", name)
            }

            Self::UniformBufferTooSmall {
                required,
                available,
            } => {
                write!(
                    f,
                    "Uniform buffer is too small: required {}, available {}",
                    required, available
                )
            }

            Self::UniformBindingNotFound { binding } => {
                write!(f, "No uniform buffer bound to binding point {}", binding)
            }

            Self::ShaderNotFileBacked => {
                write!(f, "Shader was not created from files")
            }

            Self::UnsupportedGraphicsFeature { feature } => {
                write!(f, "Unsupported graphics feature: {}", feature)
            }

            Self::InvalidShaderStorageBufferSize { size, maximum } => {
                write!(
                    f,
                    "Invalid shader storage buffer size: {}, maximum {}",
                    size, maximum
                )
            }

            Self::ShaderStorageBufferOutOfBounds {
                offset,
                size,
                capacity,
            } => {
                write!(
                    f,
                    "Shader storage buffer out of bounds: offset {}, size {}, capacity {}",
                    offset, size, capacity
                )
            }

            Self::InvalidShaderStorageBindingPoint { binding, maximum } => {
                write!(
                    f,
                    "Invalid shader storage binding point: {}, available binding points: {}",
                    binding, maximum
                )
            }

            Self::TextureCreation(message) => {
                write!(f, "Texture creation failed: {message}")
            }

            Self::TextureImageLoad { path, source } => {
                write!(f, "Failed to load texture '{}': {source}", path.display(),)
            }

            Self::InvalidTextureDimensions { width, height } => {
                write!(f, "Invalid texture dimensions: {width}x{height}",)
            }

            Self::InvalidTextureDataSize { expected, received } => {
                write!(
                    f,
                    "Invalid texture data size: expected {expected} bytes, received {received}",
                )
            }

            Self::InvalidTextureConfig => {
                write!(f, "Invalid texture configuration")
            }

            Self::InvalidTextureUnit { unit, maximum } => {
                write!(
                    f,
                    "Invalid texture unit {unit}: available unit count is {maximum}",
                )
            }

            Self::TextureSizeOverflow => {
                write!(f, "Texture data size overflow")
            }

            Self::SamplerCreation(message) => {
                write!(f, "Sampler creation failed: {message}")
            }

            Self::IncompatibleTextureSampler => {
                write!(
                    f,
                    "Sampler requires mipmaps but the texture has no generated mipmaps"
                )
            }

            Self::MaterialTextureUnitConflict { unit } => {
                write!(
                    f,
                    "Texture unit {unit} is already used by another material texture"
                )
            }

            Self::MaterialParameterConflict { name } => {
                write!(f, "Material parameter '{name}' is already defined")
            }

            Self::InvalidLightConfiguration => {
                write!(f, "Invalid light configuration")
            }

            Self::InvalidNormalMatrix => {
                write!(f, "Unable to compute a valid normal matrix")
            }

            Self::ModelLoad { path, source } => {
                write!(f, "Failed to load model '{}': {}", path.display(), source,)
            }

            Self::InvalidModelData => {
                write!(f, "Invalid model data")
            }

            Self::AssetPath { path, source } => {
                write!(
                    f,
                    "Unable to resolve asset path '{}': {}",
                    path.display(),
                    source,
                )
            }

            Self::AssetNotFound => {
                write!(f, "Asset not found")
            }

            Self::AssetReferenceOverflow => {
                write!(f, "Asset reference count overflow")
            }

            Self::AssetManagedResource => {
                write!(f, "Resource is managed by the asset manager",)
            }

            Self::InvalidEntity => {
                write!(f, "Invalid scene entity")
            }

            Self::SceneHierarchyCycle => {
                write!(f, "Scene hierarchy cycle detected")
            }

            Self::SceneCameraNotFound => {
                write!(f, "No active scene camera found")
            }

            Self::InvalidSceneCameraTransform => {
                write!(f, "Invalid scene camera transform")
            }

            Self::InvalidSceneTransform => {
                write!(f, "Invalid scene transform")
            }

            Self::InvalidCubemapFaceData {
                face,
                expected,
                received,
            } => {
                write!(
                    f,
                    "Invalid cubemap face {:?} data: expected {} bytes, received {}",
                    face, expected, received,
                )
            }

            Self::InvalidCubemapFaceDimensions {
                face,
                expected,
                width,
                height,
            } => {
                write!(
                    f,
                    "Invalid cubemap face {:?} dimensions: expected {}x{}, received {}x{}",
                    face, expected, expected, width, height,
                )
            }

            Self::FramebufferCreation(message) => {
                write!(f, "Framebuffer creation failed: {}", message)
            }

            Self::RenderbufferCreation(message) => {
                write!(f, "Renderbuffer creation failed: {}", message)
            }

            Self::IncompleteFramebuffer(status) => {
                write!(f, "Incomplete framebuffer: 0x{:04X}", status)
            }

            Self::EmptyFramebuffer => {
                write!(f, "Framebuffer has no attachments")
            }

            Self::DuplicateFramebufferAttachment => {
                write!(f, "Duplicate framebuffer attachment")
            }

            Self::FramebufferAttachmentSizeMismatch => {
                write!(f, "Framebuffer attachment dimensions mismatch")
            }

            Self::InvalidFramebufferDimensions { width, height } => {
                write!(f, "Invalid framebuffer dimensions: {}x{}", width, height,)
            }

            Self::TooManyColorAttachments { requested, maximum } => {
                write!(
                    f,
                    "Too many color attachments: requested {}, maximum {}",
                    requested, maximum,
                )
            }

            Self::InvalidRenderTargetConfig => {
                write!(f, "Invalid render target configuration")
            }

            Self::RenderTargetDestroyed => {
                write!(f, "Render target has been destroyed")
            }

            Self::RenderTargetAlreadyBound => {
                write!(f, "Render target is already bound")
            }

            Self::InvalidViewport => {
                write!(f, "Invalid viewport")
            }

            Self::InvalidScissorRect => {
                write!(f, "Invalid scissor rectangle")
            }

            Self::ViewportTooLarge => {
                write!(f, "Viewport exceeds graphics capabilities")
            }

            Self::InstanceBufferCreation(message) => {
                write!(f, "Failed to create instance buffer: {message}")
            }

            Self::InvalidInstanceCapacity => {
                write!(f, "Invalid instance buffer capacity")
            }

            Self::InvalidInstanceData => {
                write!(f, "Invalid instance data")
            }

            Self::InstanceCapacityExceeded {
                requested,
                capacity,
            } => {
                write!(
                    f,
                    "Instance capacity exceeded: requested {requested}, capacity {capacity}"
                )
            }

            Self::InstanceAttributeConflict(location) => {
                write!(
                    f,
                    "Instance attribute conflicts with vertex attribute at location {location}"
                )
            }

            Self::ComputeShaderCompilation(message) => {
                write!(f, "Compute shader compilation failed: {message}")
            }

            Self::ComputeShaderLinking(message) => {
                write!(f, "Compute shader linking failed: {message}")
            }

            Self::ComputeShaderCreation(message) => {
                write!(f, "Compute shader creation failed: {message}")
            }

            Self::ComputeExecution(message) => {
                write!(f, "Compute execution failed: {message}")
            }

            Self::InvalidWorkgroupCount => {
                write!(f, "Invalid compute workgroup count")
            }

            Self::InvalidComputeUniform(name) => {
                write!(f, "Invalid compute uniform: {name}")
            }

            Self::InvalidTextureFormat => {
                write!(f, "Invalid texture format for this operation")
            }

            Self::InvalidFramebufferAttachmentFormat => {
                write!(f, "Invalid framebuffer attachment format")
            }

            Self::ConflictingDepthAttachments => {
                write!(f, "Framebuffer cannot have multiple depth attachments")
            }

            Self::InvalidShadowMapConfig => {
                write!(f, "Invalid shadow map configuration")
            }

            Self::InvalidShadowLightDirection => {
                write!(f, "Invalid shadow light direction")
            }

            Self::InvalidShadowCamera => {
                write!(f, "Invalid shadow camera")
            }

            Self::ShadowMapDestroyed => {
                write!(f, "Shadow map has been destroyed")
            }

            Self::ShadowMapAlreadyBound => {
                write!(f, "Shadow map framebuffer is already bound")
            }

            Self::InvalidPbrMaterialProperties => {
                write!(f, "Invalid PBR material properties")
            }

            Self::InvalidPbrTextureFormat => {
                write!(f, "Invalid PBR texture format")
            }

            Self::InvalidPbrNormalStrength => {
                write!(f, "Invalid PBR normal strength")
            }

            Self::InvalidPbrTiling => {
                write!(f, "Invalid PBR tiling")
            }

            Self::InvalidIblConfig => {
                write!(f, "Invalid IBL configuration")
            }

            Self::IblEnvironmentDestroyed => {
                write!(f, "IBL environment has been destroyed")
            }

            Self::PostProcessPassDestroyed => {
                write!(f, "Post-processing pass has been destroyed")
            }

            Self::PostProcessFeedbackLoop => {
                write!(
                    f,
                    "Post-processing input texture is attached to the destination framebuffer"
                )
            }

            Self::InvalidPostProcessInput => {
                write!(f, "Invalid post-processing input texture")
            }

            Self::PingPongTargetsDestroyed => {
                write!(f, "Ping-pong render targets have been destroyed")
            }

            Self::InvalidPingPongTargetsConfig => {
                write!(f, "Invalid ping-pong render targets configuration")
            }

            Self::PostProcessPipelineDestroyed => {
                write!(f, "Post-processing pipeline has been destroyed")
            }

            Self::InvalidPostProcessPipelineConfig => {
                write!(f, "Invalid post-processing pipeline configuration")
            }

            Self::InvalidPostProcessPassIndex { index } => {
                write!(f, "Invalid post-processing pass index: {index}")
            }

            Self::InvalidHdrConfig => {
                write!(f, "Invalid HDR configuration")
            }

            Self::InvalidBloomConfig => {
                write!(f, "Invalid bloom configuration")
            }

            Self::BloomDestroyed => {
                write!(f, "Bloom resources have been destroyed")
            }

            Self::InvalidBloomInput => {
                write!(f, "Invalid bloom input texture")
            }
        }
    }
}

impl std::error::Error for EngineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ResourceBudgetExceeded(error) => Some(error),
            Self::ShaderFileRead { source, .. } => Some(source),
            Self::TextureImageLoad { source, .. } => Some(source),
            Self::AssetPath { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<glfw::InitError> for EngineError {
    fn from(error: glfw::InitError) -> Self {
        Self::GlfwInit(error)
    }
}

pub type EngineResult<T> = Result<T, EngineError>;
