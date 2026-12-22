use crate::Material;

#[derive(Debug, Clone, Copy)]
pub struct ModelComponent {
    pub mesh: usize,
    pub material: Material,
    pub visible: bool,
}

impl ModelComponent {
    pub const fn new(mesh: usize, material: Material) -> Self {
        Self {
            mesh,
            material,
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
