#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadPoolError {
    InvalidWorkerCount,
    WorkerCreationFailed,
    PoolClosed,
    JobCancelled,
    JobPanicked,
}

impl std::fmt::Display for ThreadPoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWorkerCount => f.write_str("Invalid worker count"),
            Self::WorkerCreationFailed => f.write_str("Worker creation failed"),
            Self::PoolClosed => f.write_str("Thread pool is closed"),
            Self::JobCancelled => f.write_str("Job was cancelled"),
            Self::JobPanicked => f.write_str("Job panicked"),
        }
    }
}

impl std::error::Error for ThreadPoolError {}

pub type ThreadPoolResult<T> = Result<T, ThreadPoolError>;
