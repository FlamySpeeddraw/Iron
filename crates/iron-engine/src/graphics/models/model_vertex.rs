use crate::{Vector2, Vector3, VertexAttribute, VertexLayout};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelVertex {
    pub position: Vector3,
    pub normal: Vector3,
    pub tex_coord: Vector2,
}

impl ModelVertex {
    pub const FLOAT_COUNT: usize = 8;
    pub const STRIDE: i32 = 32;

    pub const fn new(position: Vector3, normal: Vector3, tex_coord: Vector2) -> Self {
        Self {
            position,
            normal,
            tex_coord,
        }
    }

    pub fn to_array(self) -> [f32; 8] {
        [
            self.position.x,
            self.position.y,
            self.position.z,
            self.normal.x,
            self.normal.y,
            self.normal.z,
            self.tex_coord.x,
            self.tex_coord.y,
        ]
    }

    pub fn layout() -> VertexLayout {
        VertexLayout::new(
            Self::STRIDE,
            vec![
                VertexAttribute {
                    location: 0,
                    components: 3,
                    offset: 0,
                },
                VertexAttribute {
                    location: 1,
                    components: 3,
                    offset: 12,
                },
                VertexAttribute {
                    location: 2,
                    components: 2,
                    offset: 24,
                },
            ],
        )
    }

    pub fn is_finite(&self) -> bool {
        self.position.is_finite() && self.normal.is_finite() && self.tex_coord.is_finite()
    }
}
