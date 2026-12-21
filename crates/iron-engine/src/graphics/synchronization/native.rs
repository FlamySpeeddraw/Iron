use super::{ResourceBarrier, ResourceState};
use crate::{EngineError, EngineResult, OpenGlVersion};
use glow::HasContext;

pub(crate) struct NativeSemaphore(glow::NativeFence);
unsafe impl Send for NativeSemaphore {}
impl NativeSemaphore {
    pub(crate) fn signal(gl: &glow::Context) -> EngineResult<Self> {
        unsafe {
            let sync = gl
                .fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE, 0)
                .map_err(|_| EngineError::InvalidGraphicsResource)?;
            gl.flush();
            Ok(Self(sync))
        }
    }
    pub(crate) fn wait(self, gl: &glow::Context) -> EngineResult<()> {
        unsafe {
            gl.wait_sync(self.0, 0, glow::TIMEOUT_IGNORED);
            self.destroy(gl);
            let error = gl.get_error();
            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }
        }
        Ok(())
    }
    pub(crate) fn destroy(self, gl: &glow::Context) {
        unsafe { gl.delete_sync(self.0) }
    }
}

fn bits(state: ResourceState) -> EngineResult<u32> {
    use ResourceState::*;
    Ok(match state {
        Undefined => return Err(EngineError::InvalidGraphicsResource),
        UniformRead => glow::UNIFORM_BARRIER_BIT,
        StorageRead | StorageWrite => glow::SHADER_STORAGE_BARRIER_BIT,
        TextureRead => glow::TEXTURE_FETCH_BARRIER_BIT | glow::SHADER_IMAGE_ACCESS_BARRIER_BIT,
        ImageWrite => glow::SHADER_IMAGE_ACCESS_BARRIER_BIT,
        RenderTarget | Present => glow::FRAMEBUFFER_BARRIER_BIT | glow::TEXTURE_FETCH_BARRIER_BIT,
        BufferCopyRead | BufferCopyWrite => glow::BUFFER_UPDATE_BARRIER_BIT,
        TextureCopyRead | TextureCopyWrite => {
            glow::TEXTURE_UPDATE_BARRIER_BIT | glow::FRAMEBUFFER_BARRIER_BIT
        }
        VertexRead => glow::VERTEX_ATTRIB_ARRAY_BARRIER_BIT,
        IndexRead => glow::ELEMENT_ARRAY_BARRIER_BIT,
        IndirectRead => glow::COMMAND_BARRIER_BIT,
    })
}
fn barrier_mask(version: OpenGlVersion, barriers: &[ResourceBarrier]) -> EngineResult<u32> {
    let mut mask = 0;
    for barrier in barriers {
        let flags = bits(barrier.after)?;
        if barrier.requires_ordering() {
            if version < OpenGlVersion::new(4, 2)
                || (version < OpenGlVersion::V4_3
                    && matches!(barrier.before, ResourceState::StorageWrite))
                || (version < OpenGlVersion::V4_3 && flags & glow::SHADER_STORAGE_BARRIER_BIT != 0)
            {
                return Err(EngineError::UnsupportedGraphicsFeature {
                    feature: "Resource memory barriers",
                });
            }
            mask |= flags;
        }
    }
    Ok(mask)
}
pub(crate) fn apply_barriers(
    gl: &glow::Context,
    version: OpenGlVersion,
    barriers: &[ResourceBarrier],
) -> EngineResult<()> {
    let mask = barrier_mask(version, barriers)?;
    if mask != 0 {
        unsafe {
            gl.memory_barrier(mask);
            let error = gl.get_error();
            if error != glow::NO_ERROR {
                return Err(EngineError::OpenGlError(error));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ResourceState::*;
    #[test]
    fn combines_consumer_masks_without_read_read_barriers() {
        let mask = barrier_mask(
            OpenGlVersion::V4_3,
            &[
                ResourceBarrier::new(StorageWrite, IndirectRead),
                ResourceBarrier::new(StorageWrite, VertexRead),
                ResourceBarrier::new(StorageRead, StorageRead),
                ResourceBarrier::new(Undefined, ImageWrite),
            ],
        )
        .unwrap();
        assert_eq!(
            mask,
            glow::COMMAND_BARRIER_BIT | glow::VERTEX_ATTRIB_ARRAY_BARRIER_BIT
        );
    }
    #[test]
    fn rejects_unsupported_and_invalid_barriers() {
        assert!(
            barrier_mask(
                OpenGlVersion::V3_3,
                &[ResourceBarrier::new(ImageWrite, TextureRead)]
            )
            .is_err()
        );
        assert!(
            barrier_mask(
                OpenGlVersion::new(4, 2),
                &[ResourceBarrier::new(StorageWrite, BufferCopyRead)]
            )
            .is_err()
        );
        assert!(
            barrier_mask(
                OpenGlVersion::V4_3,
                &[ResourceBarrier::new(StorageWrite, Undefined)]
            )
            .is_err()
        );
    }
}
