#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedContextError {
    ContextCreationFailed,
    ContextActivationFailed,
    WorkerCreationFailed,
    WorkerClosed,
    WorkerPanicked,
    InvalidUploadData,
    ResourceCreationFailed(String),
    SynchronizationFailed(String),
    UploadCancelled,
}

impl std::fmt::Display for SharedContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContextCreationFailed => f.write_str("Shared context creation failed"),
            Self::ContextActivationFailed => f.write_str("Shared context activation failed"),
            Self::WorkerCreationFailed => f.write_str("GPU worker creation failed"),
            Self::WorkerClosed => f.write_str("GPU worker is closed"),
            Self::WorkerPanicked => f.write_str("GPU worker panicked"),
            Self::InvalidUploadData => f.write_str("Invalid GPU upload data"),
            Self::ResourceCreationFailed(error) => {
                write!(f, "GPU resource creation failed: {error}")
            }
            Self::SynchronizationFailed(error) => {
                write!(f, "GPU synchronization failed: {error}")
            }
            Self::UploadCancelled => f.write_str("GPU upload cancelled"),
        }
    }
}

impl std::error::Error for SharedContextError {}

pub type SharedContextResult<T> = Result<T, SharedContextError>;
