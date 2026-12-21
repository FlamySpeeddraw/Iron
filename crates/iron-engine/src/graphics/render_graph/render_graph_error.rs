use std::{error::Error, fmt};

use super::{RenderPassId, RenderResourceId};

#[derive(Debug)]
pub enum RenderGraphError {
    InvalidResourceDescriptor,
    InvalidPassDescriptor,
    InvalidName,
    DuplicateName(String),
    ResourceNotFound(RenderResourceId),
    PassNotFound(RenderPassId),
    ResourceInUse(RenderResourceId),
    PassInUse(RenderPassId),
    SelfDependency(RenderPassId),
    UninitializedResource {
        pass: RenderPassId,
        resource: RenderResourceId,
    },
    CyclicDependency,
    IdentifierOverflow,
    RevisionOverflow,
    StaleCompilation,
    InvalidFramebufferSize,
    InvalidAllocation,
    Execution(crate::EngineError),
}

impl fmt::Display for RenderGraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidResourceDescriptor => {
                write!(f, "Invalid render resource descriptor")
            }
            Self::InvalidPassDescriptor => {
                write!(f, "Invalid render pass descriptor")
            }
            Self::InvalidName => {
                write!(f, "Invalid render graph name")
            }
            Self::DuplicateName(name) => {
                write!(f, "Duplicate render graph name: {name}")
            }
            Self::ResourceNotFound(id) => {
                write!(f, "Render resource not found: {id:?}")
            }
            Self::PassNotFound(id) => {
                write!(f, "Render pass not found: {id:?}")
            }
            Self::ResourceInUse(id) => {
                write!(f, "Render resource is in use: {id:?}")
            }
            Self::PassInUse(id) => {
                write!(f, "Render pass is in use: {id:?}")
            }
            Self::SelfDependency(id) => {
                write!(f, "Render pass depends on itself: {id:?}")
            }
            Self::UninitializedResource { pass, resource } => {
                write!(f, "Pass {pass:?} reads uninitialized resource {resource:?}")
            }
            Self::CyclicDependency => {
                write!(f, "Cyclic render graph dependency")
            }
            Self::IdentifierOverflow => {
                write!(f, "Render graph identifier overflow")
            }
            Self::RevisionOverflow => {
                write!(f, "Render graph revision overflow")
            }
            Self::StaleCompilation => {
                write!(f, "Compiled render graph is outdated")
            }
            Self::InvalidFramebufferSize => {
                write!(f, "Invalid framebuffer size")
            }
            Self::InvalidAllocation => {
                write!(f, "Invalid render resource allocation")
            }
            Self::Execution(error) => {
                write!(f, "Render graph execution failed: {error}")
            }
        }
    }
}

impl Error for RenderGraphError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Execution(error) => Some(error),
            _ => None,
        }
    }
}

impl From<crate::EngineError> for RenderGraphError {
    fn from(error: crate::EngineError) -> Self {
        Self::Execution(error)
    }
}

pub type RenderGraphResult<T> = Result<T, RenderGraphError>;
