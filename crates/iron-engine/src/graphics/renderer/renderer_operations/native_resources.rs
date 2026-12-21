use crate::{
    GpuBufferUploadKind, GpuUploadedResource, SharedContextError, SharedContextResult,
    TextureConfig, TextureFormat, TextureMinFilter,
    graphics::{
        buffers::{ShaderStorageBuffer, UniformBuffer, VertexBuffer},
        shared_context::GpuNativeResource,
        textures::Texture2D,
    },
};

use super::super::Renderer;

impl Renderer {
    pub(crate) fn adopt_native_resource(
        &mut self,
        resource: GpuNativeResource,
    ) -> SharedContextResult<GpuUploadedResource> {
        if let Err(error) = self.validate_resource_allocation(resource.estimated_bytes()) {
            resource.destroy(&self.gl);

            return Err(SharedContextError::ResourceCreationFailed(
                error.to_string(),
            ));
        }

        match resource {
            GpuNativeResource::Texture2D {
                handle,
                width,
                height,
                mip_levels,
            } => {
                let generate_mipmaps = mip_levels > 1;

                let config = TextureConfig {
                    generate_mipmaps,
                    min_filter: if generate_mipmaps {
                        TextureMinFilter::LinearMipmapLinear
                    } else {
                        TextureMinFilter::Linear
                    },
                    ..TextureConfig::default()
                };

                let texture =
                    Texture2D::from_native(handle, width, height, TextureFormat::Rgba8, config);

                Ok(GpuUploadedResource::Texture(self.textures.insert(texture)))
            }

            GpuNativeResource::Buffer { handle, kind, size } => match kind {
                GpuBufferUploadKind::Vertex => {
                    let buffer = VertexBuffer::from_native(handle, size);

                    Ok(GpuUploadedResource::VertexBuffer(
                        self.vertex_buffers.insert(buffer),
                    ))
                }

                GpuBufferUploadKind::Uniform => {
                    let buffer = UniformBuffer::from_native(handle, size);

                    Ok(GpuUploadedResource::UniformBuffer(
                        self.uniform_buffers.insert(buffer),
                    ))
                }

                GpuBufferUploadKind::ShaderStorage => {
                    let buffer = ShaderStorageBuffer::from_native(handle, size);

                    Ok(GpuUploadedResource::ShaderStorageBuffer(
                        self.shader_storage_buffers.insert(buffer),
                    ))
                }

                GpuBufferUploadKind::Index => {
                    GpuNativeResource::Buffer { handle, kind, size }.destroy(&self.gl);

                    Err(SharedContextError::InvalidUploadData)
                }
            },
        }
    }
}
