#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum CameraClearMode {
    None,

    #[default]
    Default,

    ColorDepth([f32; 4]),
}

impl CameraClearMode {
    pub const fn clears_buffers(&self) -> bool {
        !matches!(self, Self::None)
    }

    pub const fn color(&self) -> Option<[f32; 4]> {
        match self {
            Self::ColorDepth(color) => Some(*color),
            _ => None,
        }
    }
}
