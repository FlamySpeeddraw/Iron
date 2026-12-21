use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use super::{
    GpuUploadHandle, SharedContextError, SharedContextResult,
    gpu_native_resource::GpuNativeResource,
};

pub(crate) struct GpuResourceTransfer {
    pub(crate) handle: GpuUploadHandle,
    pub(crate) resource: GpuNativeResource,
    pub(crate) uploaded_bytes: usize,
    pub(crate) elapsed: Option<std::time::Duration>,
}

pub(crate) struct GpuResourceTransferSender {
    sender: Sender<GpuResourceTransfer>,
}

pub(crate) struct GpuResourceTransferReceiver {
    receiver: Receiver<GpuResourceTransfer>,
}

impl GpuResourceTransferSender {
    pub(crate) fn send(&self, transfer: GpuResourceTransfer) -> Result<(), GpuResourceTransfer> {
        self.sender.send(transfer).map_err(|error| error.0)
    }
}

impl GpuResourceTransferReceiver {
    pub(crate) fn receive(&self) -> SharedContextResult<Option<GpuResourceTransfer>> {
        match self.receiver.try_recv() {
            Ok(transfer) => Ok(Some(transfer)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(SharedContextError::WorkerClosed),
        }
    }
}

pub(crate) fn gpu_resource_transfer_channel()
-> (GpuResourceTransferSender, GpuResourceTransferReceiver) {
    let (sender, receiver) = mpsc::channel();

    (
        GpuResourceTransferSender { sender },
        GpuResourceTransferReceiver { receiver },
    )
}
