use crate::{
    EngineError, EngineResult, MeshId, RenderContext, ShaderId, VertexAttribute, VertexLayout,
};

#[derive(Debug)]
pub struct FullscreenTriangle {
    mesh: Option<MeshId>,
}

impl FullscreenTriangle {
    const VERTICES: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];

    const INDICES: [u32; 3] = [0, 1, 2];

    pub fn new(ctx: &mut RenderContext<'_>) -> EngineResult<Self> {
        let layout = Self::layout();

        let mesh = ctx.create_mesh(&Self::VERTICES, &Self::INDICES, &layout)?;

        Ok(Self { mesh: Some(mesh) })
    }

    fn layout() -> VertexLayout {
        VertexLayout::new(
            8,
            vec![VertexAttribute {
                location: 0,
                components: 2,
                offset: 0,
            }],
        )
    }

    pub fn mesh(&self) -> EngineResult<MeshId> {
        self.mesh.ok_or(EngineError::InvalidGraphicsResource)
    }

    pub fn is_valid(&self) -> bool {
        self.mesh.is_some()
    }

    pub fn is_destroyed(&self) -> bool {
        self.mesh.is_none()
    }

    pub const fn vertex_count(&self) -> usize {
        3
    }

    pub const fn triangle_count(&self) -> usize {
        1
    }

    pub fn draw(&self, ctx: &mut RenderContext<'_>, shader: ShaderId) -> EngineResult<()> {
        ctx.draw_mesh(self.mesh()?, shader)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if let Some(mesh) = self.mesh {
            ctx.delete_mesh(mesh)?;
            self.mesh = None;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_layout() {
        assert!(FullscreenTriangle::layout().is_valid());
    }

    #[test]
    fn vertex_count() {
        assert_eq!(FullscreenTriangle::VERTICES.len() / 2, 3);
    }

    #[test]
    fn index_count() {
        assert_eq!(FullscreenTriangle::INDICES.len(), 3);
    }

    #[test]
    fn counter_clockwise_winding() {
        let vertices = FullscreenTriangle::VERTICES;

        let ab_x = vertices[2] - vertices[0];
        let ab_y = vertices[3] - vertices[1];

        let ac_x = vertices[4] - vertices[0];
        let ac_y = vertices[5] - vertices[1];

        assert!(ab_x * ac_y - ab_y * ac_x > 0.0);
    }

    #[test]
    fn destroyed_triangle() {
        let triangle = FullscreenTriangle { mesh: None };

        assert!(!triangle.is_valid());
        assert!(triangle.is_destroyed());
        assert!(triangle.mesh().is_err());
    }
}
