use crate::{
    BlendMode, Camera, CubemapId, CullMode, DepthFunction, EngineResult, MeshId, PolygonMode,
    RenderContext, RenderState, ShaderId, VertexAttribute, VertexLayout,
};

const VERTEX_SHADER: &str = include_str!("../../../assets/shaders/skybox.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../../../assets/shaders/skybox.frag.glsl");

const VERTICES: [f32; 24] = [
    -1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 1.0, -1.0,
    1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
];

const INDICES: [u32; 36] = [
    4, 5, 6, 6, 7, 4, 1, 0, 3, 3, 2, 1, 0, 4, 7, 7, 3, 0, 5, 1, 2, 2, 6, 5, 7, 6, 2, 2, 3, 7, 0, 1,
    5, 5, 4, 0,
];

pub struct Skybox {
    cubemap: CubemapId,
    mesh: MeshId,
    shader: ShaderId,
}

impl Skybox {
    pub fn new(ctx: &mut RenderContext<'_>, cubemap: CubemapId) -> EngineResult<Self> {
        ctx.cubemap_size(cubemap)?;

        let shader = ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER)?;

        let layout = VertexLayout {
            stride: 12,
            attributes: vec![VertexAttribute {
                location: 0,
                components: 3,
                offset: 0,
            }],
        };

        let mesh = match ctx.create_mesh(&VERTICES, &INDICES, &layout) {
            Ok(mesh) => mesh,
            Err(error) => {
                let _ = ctx.delete_shader(shader);
                return Err(error);
            }
        };

        if let Err(error) = ctx.set_uniform_int(shader, "uSkybox", 0) {
            let _ = ctx.delete_mesh(mesh);
            let _ = ctx.delete_shader(shader);

            return Err(error);
        }

        Ok(Self {
            cubemap,
            mesh,
            shader,
        })
    }

    pub fn cubemap(&self) -> CubemapId {
        self.cubemap
    }

    pub fn set_cubemap(&mut self, ctx: &RenderContext<'_>, cubemap: CubemapId) -> EngineResult<()> {
        ctx.cubemap_size(cubemap)?;

        self.cubemap = cubemap;

        Ok(())
    }

    pub fn render(&self, ctx: &mut RenderContext<'_>, camera: &Camera) -> EngineResult<()> {
        let previous_state = ctx.render_state();

        ctx.set_render_state(RenderState {
            polygon_mode: PolygonMode::Fill,
            cull_mode: CullMode::None,
            depth_test: true,
            depth_write: false,
            depth_function: DepthFunction::LessOrEqual,
            blend_mode: BlendMode::Disabled,
            ..previous_state
        });

        let result = self.draw(ctx, camera);

        ctx.set_render_state(previous_state);

        result
    }

    fn draw(&self, ctx: &mut RenderContext<'_>, camera: &Camera) -> EngineResult<()> {
        ctx.set_uniform_mat4(self.shader, "uView", camera.view_matrix().to_array())?;

        ctx.set_uniform_mat4(
            self.shader,
            "uProjection",
            camera.projection_matrix().to_array(),
        )?;

        ctx.bind_cubemap(self.cubemap, 0)?;

        let result = ctx.draw_mesh(self.mesh, self.shader);

        let unbind_result = ctx.unbind_cubemap(0);

        result.and(unbind_result)
    }

    pub fn destroy(self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let mesh_result = ctx.delete_mesh(self.mesh);
        let shader_result = ctx.delete_shader(self.shader);

        mesh_result.and(shader_result)
    }
}
