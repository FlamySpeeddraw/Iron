use super::GpuUploadRequest;

#[derive(Debug, Default)]
pub struct GpuUploadBatch {
    pub(crate) commands: Vec<GpuUploadRequest>,
}

impl GpuUploadBatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, command: GpuUploadRequest) -> &mut Self {
        self.commands.push(command);
        self
    }

    pub fn commands(&self) -> &[GpuUploadRequest] {
        &self.commands
    }

    pub fn byte_count(&self) -> Option<usize> {
        self.commands.iter().try_fold(0usize, |bytes, request| {
            bytes.checked_add(request.byte_count())
        })
    }
}

impl FromIterator<GpuUploadRequest> for GpuUploadBatch {
    fn from_iter<T: IntoIterator<Item = GpuUploadRequest>>(iter: T) -> Self {
        Self {
            commands: iter.into_iter().collect(),
        }
    }
}
