use std::collections::BTreeMap;

use crate::{RenderTarget, ShaderStorageBufferId, TextureId, UniformBufferId};

use super::{
    RenderGraph, RenderGraphError, RenderGraphResult, RenderResourceId, RenderResourceKind,
};

#[derive(Debug, Clone, Copy)]
pub enum RenderExternalResource<'a> {
    Texture(TextureId),
    RenderTarget(&'a RenderTarget),
    UniformBuffer(UniformBufferId),
    ShaderStorageBuffer(ShaderStorageBufferId),
}

impl RenderExternalResource<'_> {
    pub const fn kind(self) -> RenderResourceKind {
        match self {
            Self::Texture(_) => RenderResourceKind::Texture,
            Self::RenderTarget(_) => RenderResourceKind::RenderTarget,
            Self::UniformBuffer(_) => RenderResourceKind::UniformBuffer,
            Self::ShaderStorageBuffer(_) => RenderResourceKind::ShaderStorageBuffer,
        }
    }

    pub fn texture(self) -> Option<TextureId> {
        match self {
            Self::Texture(id) => Some(id),
            Self::RenderTarget(target) => target.color_texture().ok(),
            _ => None,
        }
    }
}

#[derive(Debug, Default)]
pub struct RenderExternalResources<'a> {
    resources: BTreeMap<RenderResourceId, RenderExternalResource<'a>>,
}

impl<'a> RenderExternalResources<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.resources.len()
    }

    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }

    pub fn bind(
        &mut self,
        graph: &RenderGraph,
        id: RenderResourceId,
        resource: RenderExternalResource<'a>,
    ) -> RenderGraphResult<()> {
        let logical = graph
            .resource(id)
            .ok_or(RenderGraphError::ResourceNotFound(id))?;

        if !logical.is_external() || logical.kind() != resource.kind() {
            return Err(RenderGraphError::InvalidAllocation);
        }

        self.resources.insert(id, resource);

        Ok(())
    }

    pub(super) fn has_aliases(&self) -> bool {
        for (index, left) in self.resources.values().enumerate() {
            if self
                .resources
                .values()
                .skip(index + 1)
                .any(|right| match (*left, *right) {
                    (
                        RenderExternalResource::UniformBuffer(a),
                        RenderExternalResource::UniformBuffer(b),
                    ) => a == b,
                    (
                        RenderExternalResource::ShaderStorageBuffer(a),
                        RenderExternalResource::ShaderStorageBuffer(b),
                    ) => a == b,
                    _ => left.texture().is_some_and(|id| right.texture() == Some(id)),
                })
            {
                return true;
            }
        }
        false
    }

    pub fn get(&self, id: RenderResourceId) -> Option<RenderExternalResource<'a>> {
        self.resources.get(&id).copied()
    }

    pub fn remove(&mut self, id: RenderResourceId) -> Option<RenderExternalResource<'a>> {
        self.resources.remove(&id)
    }

    pub fn clear(&mut self) {
        self.resources.clear();
    }
}
