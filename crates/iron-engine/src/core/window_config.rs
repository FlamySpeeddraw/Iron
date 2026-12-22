pub type WindowId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VSync {
    Disabled,
    Enabled,
}

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub vsync: VSync,
    pub clear_color: [f32; 4],
    pub debug_context: bool,
    pub asynchronous_uploads: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            title: String::from("Iron Engine"),
            vsync: VSync::Enabled,
            clear_color: [1.0, 1.0, 1.0, 1.0],
            debug_context: cfg!(debug_assertions),
            asynchronous_uploads: false,
        }
    }
}
