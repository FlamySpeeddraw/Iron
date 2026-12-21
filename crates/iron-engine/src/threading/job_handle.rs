use std::sync::mpsc::{Receiver, TryRecvError};

use super::{ThreadPoolError, ThreadPoolResult};

pub struct JobHandle<T> {
    receiver: Receiver<ThreadPoolResult<T>>,
}

impl<T> JobHandle<T> {
    pub(crate) fn new(receiver: Receiver<ThreadPoolResult<T>>) -> Self {
        Self { receiver }
    }

    pub fn wait(self) -> ThreadPoolResult<T> {
        self.receiver
            .recv()
            .map_err(|_| ThreadPoolError::JobCancelled)?
    }

    pub fn try_take(&self) -> ThreadPoolResult<Option<T>> {
        match self.receiver.try_recv() {
            Ok(result) => result.map(Some),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(ThreadPoolError::JobCancelled),
        }
    }
}
