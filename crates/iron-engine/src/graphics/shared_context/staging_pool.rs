use super::{
    GpuTransferStatistics, SharedContextError, SharedContextResult,
    gpu_native_upload::GpuNativeUpload,
};
use glow::HasContext;

const BUFFERS: usize = 2;
const PER_BUFFER: usize = 3;
pub(super) const SLOTS: usize = BUFFERS * PER_BUFFER;
pub(super) const SLOT_BYTES: usize = 1 << 20;

#[derive(Clone, Copy)]
pub(super) struct StagingSlice {
    pub buffer: glow::NativeBuffer,
    pub offset: i32,
}

pub(super) struct StagingPool<'a> {
    pub gl: &'a glow::Context,
    buffers: Vec<glow::NativeBuffer>,
}

impl<'a> StagingPool<'a> {
    pub fn new(gl: &'a glow::Context) -> SharedContextResult<Self> {
        let mut pool = Self {
            gl,
            buffers: Vec::with_capacity(BUFFERS),
        };
        for _ in 0..BUFFERS {
            unsafe {
                let buffer = gl
                    .create_buffer()
                    .map_err(SharedContextError::ResourceCreationFailed)?;
                pool.buffers.push(buffer);
                gl.bind_buffer(glow::COPY_READ_BUFFER, Some(buffer));
                gl.buffer_data_size(
                    glow::COPY_READ_BUFFER,
                    (PER_BUFFER * SLOT_BYTES) as i32,
                    glow::STREAM_DRAW,
                );
                gl.bind_buffer(glow::COPY_READ_BUFFER, None);
            }
            GpuNativeUpload::check_error(gl)?;
        }
        Ok(pool)
    }
    pub fn statistics(&self) -> GpuTransferStatistics {
        GpuTransferStatistics {
            staging_bytes: (SLOTS * SLOT_BYTES) as u64,
            slot_bytes: SLOT_BYTES,
            slots: SLOTS,
            ..Default::default()
        }
    }
    pub fn stage(
        &self,
        slot: usize,
        offset: usize,
        data: &[u8],
    ) -> SharedContextResult<StagingSlice> {
        if slot >= SLOTS || offset > SLOT_BYTES || data.len() > SLOT_BYTES - offset {
            return Err(SharedContextError::InvalidUploadData);
        }
        let buffer = self.buffers[slot / PER_BUFFER];
        let offset = ((slot % PER_BUFFER) * SLOT_BYTES + offset) as i32;
        unsafe {
            self.gl.bind_buffer(glow::COPY_READ_BUFFER, Some(buffer));
            self.gl
                .buffer_sub_data_u8_slice(glow::COPY_READ_BUFFER, offset, data);
            self.gl.bind_buffer(glow::COPY_READ_BUFFER, None);
        }
        GpuNativeUpload::check_error(self.gl)?;
        Ok(StagingSlice { buffer, offset })
    }
}
impl Drop for StagingPool<'_> {
    fn drop(&mut self) {
        for buffer in self.buffers.drain(..) {
            unsafe { self.gl.delete_buffer(buffer) }
        }
    }
}
