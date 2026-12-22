#[derive(Debug)]
pub struct BackendError(pub String);
impl std::fmt::Display for BackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for BackendError {}
pub type BackendResult<T> = Result<T, BackendError>;

impl From<crate::RenderGraphError> for BackendError {
    fn from(error: crate::RenderGraphError) -> Self {
        Self(error.to_string())
    }
}
