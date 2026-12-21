#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderbufferFormat {
    Depth16,
    #[default]
    Depth24,
    Depth32F,
    Depth24Stencil8,
    Depth32FStencil8,
}

impl RenderbufferFormat {
    pub(crate) const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Depth16 => 2,
            Self::Depth32FStencil8 => 8,
            _ => 4,
        }
    }

    pub const fn has_depth(self) -> bool {
        true
    }

    pub const fn has_stencil(self) -> bool {
        matches!(self, Self::Depth24Stencil8 | Self::Depth32FStencil8)
    }

    pub(crate) const fn internal_format(self) -> u32 {
        match self {
            Self::Depth16 => glow::DEPTH_COMPONENT16,
            Self::Depth24 => glow::DEPTH_COMPONENT24,
            Self::Depth32F => glow::DEPTH_COMPONENT32F,
            Self::Depth24Stencil8 => glow::DEPTH24_STENCIL8,
            Self::Depth32FStencil8 => glow::DEPTH32F_STENCIL8,
        }
    }

    pub(crate) const fn attachment(self) -> u32 {
        if self.has_stencil() {
            glow::DEPTH_STENCIL_ATTACHMENT
        } else {
            glow::DEPTH_ATTACHMENT
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_format() {
        assert_eq!(RenderbufferFormat::default(), RenderbufferFormat::Depth24,);
    }

    #[test]
    fn depth_format() {
        assert!(RenderbufferFormat::Depth16.has_depth());
        assert!(RenderbufferFormat::Depth24.has_depth());
        assert!(RenderbufferFormat::Depth32F.has_depth());
    }

    #[test]
    fn stencil_format() {
        assert!(!RenderbufferFormat::Depth24.has_stencil());

        assert!(RenderbufferFormat::Depth24Stencil8.has_stencil());

        assert!(RenderbufferFormat::Depth32FStencil8.has_stencil());
    }

    #[test]
    fn depth_attachment() {
        assert_eq!(
            RenderbufferFormat::Depth24.attachment(),
            glow::DEPTH_ATTACHMENT,
        );
    }

    #[test]
    fn depth_stencil_attachment() {
        assert_eq!(
            RenderbufferFormat::Depth24Stencil8.attachment(),
            glow::DEPTH_STENCIL_ATTACHMENT,
        );
    }
}
