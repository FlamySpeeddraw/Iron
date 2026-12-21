use std::sync::{Arc, Mutex};

use super::{
    GpuUploadId, GpuUploadResult, GpuUploadStatus, GpuUploadedResource, SharedContextError,
    SharedContextResult,
};

#[derive(Debug)]
pub(crate) struct GpuUploadState {
    pub status: GpuUploadStatus,
    pub result: Option<SharedContextResult<GpuUploadResult>>,
}

#[derive(Debug, Clone)]
pub struct GpuUploadHandle {
    pub(crate) measure_transfer: bool,
    id: GpuUploadId,
    state: Arc<Mutex<GpuUploadState>>,
}

impl GpuUploadHandle {
    pub(crate) fn new(id: GpuUploadId, measure_transfer: bool) -> Self {
        Self {
            id,
            measure_transfer,
            state: Arc::new(Mutex::new(GpuUploadState {
                status: GpuUploadStatus::Pending,
                result: None,
            })),
        }
    }

    pub const fn id(&self) -> GpuUploadId {
        self.id
    }

    pub fn status(&self) -> GpuUploadStatus {
        self.state.lock().unwrap().status
    }

    pub fn is_finished(&self) -> bool {
        self.status().is_finished()
    }

    pub fn is_ready(&self) -> bool {
        self.status() == GpuUploadStatus::Ready
    }

    pub fn result(&self) -> Option<SharedContextResult<GpuUploadResult>> {
        self.state.lock().unwrap().result.clone()
    }

    pub(crate) fn start(&self) -> bool {
        let mut state = self.state.lock().unwrap();

        if state.status != GpuUploadStatus::Pending {
            return false;
        }

        state.status = GpuUploadStatus::Uploading;

        true
    }

    pub(crate) fn synchronize(&self) -> bool {
        let mut state = self.state.lock().unwrap();

        if state.status != GpuUploadStatus::Uploading {
            return false;
        }

        state.status = GpuUploadStatus::Synchronizing;

        true
    }

    pub(crate) fn complete(&self, result: SharedContextResult<GpuUploadResult>) -> bool {
        let mut state = self.state.lock().unwrap();

        if state.status.is_finished() {
            return false;
        }

        if result.is_ok() && state.status != GpuUploadStatus::Synchronizing {
            return false;
        }

        state.status = if result.is_ok() {
            GpuUploadStatus::Ready
        } else {
            GpuUploadStatus::Failed
        };

        state.result = Some(result);

        true
    }

    pub fn cancel(&self) -> bool {
        let mut state = self.state.lock().unwrap();

        if state.status != GpuUploadStatus::Pending {
            return false;
        }

        state.status = GpuUploadStatus::Cancelled;

        state.result = Some(Err(SharedContextError::UploadCancelled));

        true
    }

    pub fn resource(&self) -> SharedContextResult<Option<GpuUploadedResource>> {
        match self.result() {
            Some(Ok(result)) => Ok(result.resource),
            Some(Err(error)) => Err(error),
            None => Ok(None),
        }
    }

    pub fn texture(&self) -> SharedContextResult<Option<crate::TextureId>> {
        match self.resource()? {
            Some(GpuUploadedResource::Texture(id)) => Ok(Some(id)),
            Some(_) => Err(SharedContextError::InvalidUploadData),
            None => Ok(None),
        }
    }
}
