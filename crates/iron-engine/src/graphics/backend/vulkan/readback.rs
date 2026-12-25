use super::{BackendError, BackendResult, RendererBackend, VulkanBackend, resources::Storage};
use crate::{SampledFormat, SampledTexture};
use ash::vk;

pub(super) enum Readback {
    None,
    Pixel,
    Image(vk::Buffer),
}

pub(super) struct CopyTarget {
    pub buffer: vk::Buffer,
    pub offset: u64,
    pub origin: vk::Offset3D,
    pub extent: vk::Extent3D,
    pub label: &'static std::ffi::CStr,
}

impl Readback {
    pub fn copy(self, size: vk::Extent2D, storage: &Storage) -> Option<CopyTarget> {
        match self {
            Self::None => None,
            Self::Pixel => Some(CopyTarget {
                buffer: storage.buffer,
                offset: storage.size as u64,
                origin: vk::Offset3D {
                    x: (size.width / 2) as i32,
                    y: (size.height / 2) as i32,
                    z: 0,
                },
                extent: vk::Extent3D {
                    width: 1,
                    height: 1,
                    depth: 1,
                },
                label: c"Read frame pixel",
            }),
            Self::Image(buffer) => Some(CopyTarget {
                buffer,
                offset: 0,
                origin: vk::Offset3D::default(),
                extent: vk::Extent3D {
                    width: size.width,
                    height: size.height,
                    depth: 1,
                },
                label: c"Read frame image",
            }),
        }
    }
}

impl VulkanBackend {
    pub(super) fn read_frame_image(&mut self) -> BackendResult<Option<SampledTexture>> {
        self.active()?;
        let [w, h] = self.extent();
        self.check_target_extent(w, h)?;
        let _scope = self.profiler.scope("backend.submit_image");
        self.prepare_performance_overlay()?;
        let Some(started) = self.begin_frame(true)? else {
            return Ok(None);
        };
        let size = [self.chain.size.width, self.chain.size.height];
        let bytes = usize::try_from(SampledFormat::Rgba8.bytes(size))
            .map_err(|_| BackendError("Frame image size overflow".into()))?;
        let id = self.allocate_storage(bytes)?;
        let buffer = self.buffers[&id].buffer;
        let result = self
            .finish_frame(Readback::Image(buffer), started)
            .and_then(|submitted| {
                self.wait_for_submission()?;
                Ok(submitted)
            });
        if self.failure.is_some()
            && let Err(error) = result
        {
            return Err(error);
        }
        let storage = self
            .buffers
            .remove(&id)
            .ok_or_else(|| BackendError("Missing readback buffer".into()))?;
        if !result? {
            return Ok(None);
        }
        let mut data = vec![0; bytes];
        storage.mapped(bytes, |ptr| unsafe {
            std::ptr::copy_nonoverlapping(ptr, data.as_mut_ptr(), bytes)
        })?;
        if self.chain.format == vk::Format::B8G8R8A8_UNORM {
            for pixel in data.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
        SampledTexture::new(size, SampledFormat::Rgba8, 1, data).map(Some)
    }
}
