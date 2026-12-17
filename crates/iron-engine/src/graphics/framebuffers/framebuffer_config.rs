use crate::graphics::{framebuffers::RenderbufferId, textures::TextureId};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FramebufferConfig {
    pub color_attachments: Vec<TextureId>,
    pub depth_attachment: Option<RenderbufferId>,
}

impl FramebufferConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn color(texture: TextureId) -> Self {
        Self {
            color_attachments: vec![texture],
            depth_attachment: None,
        }
    }

    pub fn color_depth(texture: TextureId, depth: RenderbufferId) -> Self {
        Self {
            color_attachments: vec![texture],
            depth_attachment: Some(depth),
        }
    }

    pub fn depth_only(depth: RenderbufferId) -> Self {
        Self {
            color_attachments: Vec::new(),
            depth_attachment: Some(depth),
        }
    }

    pub fn with_color_attachment(mut self, texture: TextureId) -> Self {
        self.color_attachments.push(texture);

        self
    }

    pub fn with_depth_attachment(mut self, depth: RenderbufferId) -> Self {
        self.depth_attachment = Some(depth);

        self
    }

    pub fn is_empty(&self) -> bool {
        self.color_attachments.is_empty() && self.depth_attachment.is_none()
    }

    pub fn color_attachment_count(&self) -> usize {
        self.color_attachments.len()
    }
}
