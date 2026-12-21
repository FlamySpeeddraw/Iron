use crate::{
    BlendMode, Camera, CullMode, DepthFunction, EngineError, EngineResult, FramebufferConfig,
    FramebufferId, Matrix4, MeshId, ModelId, PolygonMode, Projection, RenderContext, ShaderId,
    TextureConfig, TextureId, Vector3,
};

use super::ShadowMapConfig;

const VERTEX_SHADER: &str = include_str!("../../../assets/shaders/shadow_depth.vert.glsl");

const FRAGMENT_SHADER: &str = include_str!("../../../assets/shaders/shadow_depth.frag.glsl");

#[derive(Debug)]
pub struct ShadowMap {
    config: ShadowMapConfig,
    framebuffer: Option<FramebufferId>,
    depth_texture: Option<TextureId>,
    shader: Option<ShaderId>,
    camera: Camera,
}

impl ShadowMap {
    pub fn new(ctx: &mut RenderContext<'_>, config: ShadowMapConfig) -> EngineResult<Self> {
        if !config.is_valid() {
            return Err(EngineError::InvalidShadowMapConfig);
        }

        let camera = Self::create_camera(config)?;

        let depth_texture = ctx.create_empty_texture_2d(
            config.resolution,
            config.resolution,
            config.format,
            TextureConfig::shadow_map(),
        )?;

        let framebuffer =
            match ctx.create_framebuffer(FramebufferConfig::depth_texture_only(depth_texture)) {
                Ok(framebuffer) => framebuffer,

                Err(error) => {
                    let _ = ctx.delete_texture(depth_texture);

                    return Err(error);
                }
            };

        let shader = match ctx.create_shader(VERTEX_SHADER, FRAGMENT_SHADER) {
            Ok(shader) => shader,

            Err(error) => {
                let _ = ctx.delete_framebuffer(framebuffer);
                let _ = ctx.delete_texture(depth_texture);

                return Err(error);
            }
        };

        Ok(Self {
            config,
            framebuffer: Some(framebuffer),
            depth_texture: Some(depth_texture),
            shader: Some(shader),
            camera,
        })
    }

    fn create_camera(config: ShadowMapConfig) -> EngineResult<Camera> {
        let mut camera = Camera::default();

        if !camera.set_projection(Projection::orthographic(
            config.extent * 2.0,
            config.near,
            config.far,
        )) {
            return Err(EngineError::InvalidShadowCamera);
        }

        if !camera.set_aspect_ratio(1.0) {
            return Err(EngineError::InvalidShadowCamera);
        }

        Self::configure_camera(
            &mut camera,
            config,
            Vector3::new(-1.0, -1.0, -1.0),
            Vector3::ZERO,
        )?;

        Ok(camera)
    }

    fn configure_camera(
        camera: &mut Camera,
        config: ShadowMapConfig,
        direction: Vector3,
        target: Vector3,
    ) -> EngineResult<()> {
        let direction = direction
            .try_normalized()
            .ok_or(EngineError::InvalidShadowLightDirection)?;

        let position = target - direction * config.distance;

        let up = if direction.dot(Vector3::UP).abs() > 0.99 {
            Vector3::new(0.0, 0.0, 1.0)
        } else {
            Vector3::UP
        };

        if !camera.set_position(position) {
            return Err(EngineError::InvalidShadowCamera);
        }

        if !camera.look_at(target, up) {
            return Err(EngineError::InvalidShadowCamera);
        }

        Ok(())
    }

    pub fn config(&self) -> ShadowMapConfig {
        self.config
    }

    pub fn resolution(&self) -> u32 {
        self.config.resolution
    }

    pub fn size(&self) -> (u32, u32) {
        self.config.size()
    }

    pub fn texel_size(&self) -> f32 {
        self.config.texel_size()
    }

    pub fn world_texel_size(&self) -> f32 {
        self.config.world_texel_size()
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn light_space_matrix(&self) -> Matrix4 {
        self.camera.view_projection_matrix()
    }

    pub fn framebuffer(&self) -> EngineResult<FramebufferId> {
        self.framebuffer.ok_or(EngineError::ShadowMapDestroyed)
    }

    pub fn depth_texture(&self) -> EngineResult<TextureId> {
        self.depth_texture.ok_or(EngineError::ShadowMapDestroyed)
    }

    pub fn shader(&self) -> EngineResult<ShaderId> {
        self.shader.ok_or(EngineError::ShadowMapDestroyed)
    }

    pub fn is_valid(&self) -> bool {
        self.framebuffer.is_some() && self.depth_texture.is_some() && self.shader.is_some()
    }

    pub fn is_destroyed(&self) -> bool {
        self.framebuffer.is_none() && self.depth_texture.is_none() && self.shader.is_none()
    }

    pub fn is_bound(&self, ctx: &RenderContext<'_>) -> bool {
        self.framebuffer.is_some() && ctx.active_framebuffer() == self.framebuffer
    }

    pub fn update(&mut self, direction: Vector3, target: Vector3) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        let mut camera = self.camera.clone();

        Self::configure_camera(&mut camera, self.config, direction, target)?;

        self.camera = camera;

        Ok(())
    }

    pub fn set_bias(&mut self, bias: f32, normal_bias: f32) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        let config = self.config.with_bias(bias).with_normal_bias(normal_bias);

        if !config.is_valid() {
            return Err(EngineError::InvalidShadowMapConfig);
        }

        self.config = config;

        Ok(())
    }

    pub fn set_pcf_radius(&mut self, radius: u32) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        let config = self.config.with_pcf_radius(radius);

        if !config.is_valid() {
            return Err(EngineError::InvalidShadowMapConfig);
        }

        self.config = config;

        Ok(())
    }

    pub fn render<F>(&self, ctx: &mut RenderContext<'_>, render: F) -> EngineResult<()>
    where
        F: FnOnce(&mut RenderContext<'_>, &ShadowMap) -> EngineResult<()>,
    {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        if self.is_bound(ctx) {
            return Err(EngineError::ShadowMapAlreadyBound);
        }

        let framebuffer = self.framebuffer()?;
        let shader = self.shader()?;

        let previous_framebuffer = ctx.active_framebuffer();
        let previous_viewport = ctx.viewport();
        let previous_scissor = ctx.scissor_rect();
        let previous_state = ctx.render_state();

        let result = ctx.profile_render_pass("shadow.mapping", |ctx| {
            ctx.bind_framebuffer(framebuffer)?;
            ctx.reset_viewport()?;
            ctx.disable_scissor()?;

            let mut state = previous_state;

            state.polygon_mode = PolygonMode::Fill;
            state.cull_mode = CullMode::None;
            state.depth_test = true;
            state.depth_write = true;
            state.depth_function = DepthFunction::Less;
            state.blend_mode = BlendMode::Disabled;

            ctx.set_render_state(state);

            ctx.clear();

            ctx.set_uniform_mat4(
                shader,
                "uLightSpaceMatrix",
                self.light_space_matrix().to_array(),
            )?;

            render(ctx, self)
        });

        let framebuffer_result = match previous_framebuffer {
            Some(framebuffer) => ctx.bind_framebuffer(framebuffer),
            None => ctx.unbind_framebuffer(),
        };

        let viewport_result = match previous_viewport {
            Some(viewport) => ctx.apply_viewport(viewport),
            None => ctx.reset_viewport(),
        };

        let scissor_result = ctx.restore_scissor(previous_scissor);

        ctx.set_render_state(previous_state);

        result
            .and(framebuffer_result)
            .and(viewport_result)
            .and(scissor_result)
    }

    pub fn draw_mesh(
        &self,
        ctx: &mut RenderContext<'_>,
        mesh: MeshId,
        model: Matrix4,
    ) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        if !self.is_bound(ctx) {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let shader = self.shader()?;

        ctx.set_uniform_mat4(shader, "uModel", model.to_array())?;

        ctx.draw_mesh(mesh, shader)
    }

    pub fn draw_model(
        &self,
        ctx: &mut RenderContext<'_>,
        model: ModelId,
        transform: Matrix4,
    ) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        if !self.is_bound(ctx) {
            return Err(EngineError::InvalidGraphicsResource);
        }

        let shader = self.shader()?;

        ctx.set_uniform_mat4(shader, "uModel", transform.to_array())?;

        ctx.draw_model_with_shader(model, shader)
    }

    pub fn bind_texture(&self, ctx: &mut RenderContext<'_>, unit: u32) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::ShadowMapDestroyed);
        }

        if self.is_bound(ctx) {
            return Err(EngineError::ShadowMapAlreadyBound);
        }

        ctx.unbind_sampler(unit)?;

        ctx.bind_texture(self.depth_texture()?, unit)
    }

    pub fn apply(
        &self,
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        unit: u32,
    ) -> EngineResult<()> {
        self.bind_texture(ctx, unit)?;

        ctx.set_uniform_int(shader, "uShadowMap", unit as i32)?;

        ctx.set_uniform_mat4(
            shader,
            "uLightSpaceMatrix",
            self.light_space_matrix().to_array(),
        )?;

        ctx.set_uniform_float(shader, "uShadowBias", self.config.bias)?;

        ctx.set_uniform_float(shader, "uShadowNormalBias", self.config.normal_bias)?;

        ctx.set_uniform_int(shader, "uShadowPcfRadius", self.config.pcf_radius as i32)?;

        ctx.set_uniform_bool(shader, "uShadowsEnabled", true)?;

        Ok(())
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if let Some(framebuffer) = self.framebuffer {
            ctx.delete_framebuffer(framebuffer)?;

            self.framebuffer = None;
        }

        if let Some(texture) = self.depth_texture {
            ctx.delete_texture(texture)?;

            self.depth_texture = None;
        }

        if let Some(shader) = self.shader {
            ctx.delete_shader(shader)?;

            self.shader = None;
        }

        Ok(())
    }
}
