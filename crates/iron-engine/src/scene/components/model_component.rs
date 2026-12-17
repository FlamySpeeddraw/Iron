use crate::ModelId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelComponent {
    pub model: ModelId,
    pub visible: bool,
}

impl ModelComponent {
    pub const fn new(model: ModelId) -> Self {
        Self {
            model,
            visible: true,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }
}
