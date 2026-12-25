#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError(pub String);
impl EngineError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    pub fn message(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for EngineError {}
pub type EngineResult<T> = Result<T, EngineError>;

impl From<crate::RenderGraphError> for EngineError {
    fn from(error: crate::RenderGraphError) -> Self {
        Self(error.to_string())
    }
}
