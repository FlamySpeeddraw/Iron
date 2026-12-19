use crate::graphics::{framebuffers::RenderbufferId, textures::TextureId};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FramebufferConfig {
    pub color_attachments: Vec<TextureId>,
    pub depth_attachment: Option<RenderbufferId>,
    pub depth_texture_attachment: Option<TextureId>,
}

impl FramebufferConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn color(texture: TextureId) -> Self {
        Self {
            color_attachments: vec![texture],
            depth_attachment: None,
            depth_texture_attachment: None,
        }
    }

    pub fn color_depth(texture: TextureId, depth: RenderbufferId) -> Self {
        Self {
            color_attachments: vec![texture],
            depth_attachment: Some(depth),
            depth_texture_attachment: None,
        }
    }

    pub fn depth_only(depth: RenderbufferId) -> Self {
        Self {
            color_attachments: Vec::new(),
            depth_attachment: Some(depth),
            depth_texture_attachment: None,
        }
    }

    pub fn color_depth_texture(texture: TextureId, depth: TextureId) -> Self {
        Self {
            color_attachments: vec![texture],
            depth_attachment: None,
            depth_texture_attachment: Some(depth),
        }
    }

    pub fn depth_texture_only(depth: TextureId) -> Self {
        Self {
            color_attachments: Vec::new(),
            depth_attachment: None,
            depth_texture_attachment: Some(depth),
        }
    }

    pub fn with_color_attachment(mut self, texture: TextureId) -> Self {
        self.color_attachments.push(texture);

        self
    }

    pub fn with_depth_attachment(mut self, depth: RenderbufferId) -> Self {
        self.depth_attachment = Some(depth);
        self.depth_texture_attachment = None;

        self
    }

    pub fn with_depth_texture_attachment(mut self, depth: TextureId) -> Self {
        self.depth_attachment = None;
        self.depth_texture_attachment = Some(depth);

        self
    }

    pub fn has_depth(&self) -> bool {
        self.depth_attachment.is_some() || self.depth_texture_attachment.is_some()
    }

    pub fn has_conflicting_depth_attachments(&self) -> bool {
        self.depth_attachment.is_some() && self.depth_texture_attachment.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.color_attachments.is_empty() && !self.has_depth()
    }

    pub fn color_attachment_count(&self) -> usize {
        self.color_attachments.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_configuration() {
        let config = FramebufferConfig::default();

        assert!(config.is_empty());
        assert!(!config.has_depth());
        assert!(!config.has_conflicting_depth_attachments());
        assert_eq!(config.color_attachment_count(), 0);
    }
}
