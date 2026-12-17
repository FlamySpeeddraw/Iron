use crate::{Matrix4, Transform};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformComponent {
    local: Transform,
    world: Matrix4,
}

impl TransformComponent {
    pub fn new(local: Transform) -> Self {
        Self {
            local,
            world: local.to_matrix(),
        }
    }

    pub fn local(&self) -> Transform {
        self.local
    }

    pub fn local_mut(&mut self) -> &mut Transform {
        &mut self.local
    }

    pub fn set_local(&mut self, local: Transform) {
        self.local = local;
    }

    pub fn local_matrix(&self) -> Matrix4 {
        self.local.to_matrix()
    }

    pub fn world_matrix(&self) -> Matrix4 {
        self.world
    }

    pub(crate) fn set_world_matrix(&mut self, world: Matrix4) {
        self.world = world;
    }
}

impl Default for TransformComponent {
    fn default() -> Self {
        Self::new(Transform::IDENTITY)
    }
}
