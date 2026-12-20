use std::path::Path;

use crate::{
    CubemapId, EngineError, EngineResult, RenderContext, ShaderId, TextureConfig, TextureFormat,
    TextureId,
};

use super::IblConfig;

const ENVIRONMENT_SHADER: &str = include_str!("../../../assets/shaders/ibl/environment.comp.glsl");

const IRRADIANCE_SHADER: &str = include_str!("../../../assets/shaders/ibl/irradiance.comp.glsl");

const PREFILTER_SHADER: &str = include_str!("../../../assets/shaders/ibl/prefilter.comp.glsl");

const BRDF_SHADER: &str = include_str!("../../../assets/shaders/ibl/brdf.comp.glsl");

#[derive(Debug)]
pub struct IblEnvironment {
    config: IblConfig,
    environment: Option<CubemapId>,
    irradiance: Option<CubemapId>,
    prefilter: Option<CubemapId>,
    brdf_lut: Option<TextureId>,
}

impl IblEnvironment {
    pub const IRRADIANCE_UNIT: u32 = 7;
    pub const PREFILTER_UNIT: u32 = 8;
    pub const BRDF_UNIT: u32 = 9;

    pub fn from_file(
        ctx: &mut RenderContext<'_>,
        path: impl AsRef<Path>,
        config: IblConfig,
    ) -> EngineResult<Self> {
        let mut texture_config = TextureConfig::render_target();

        texture_config.wrap_s = crate::TextureWrap::Repeat;

        let source =
            ctx.create_texture_2d_from_file(path, TextureFormat::Rgb16F, texture_config)?;

        let result = Self::new(ctx, source, config);

        let cleanup = ctx.delete_texture(source);

        match (result, cleanup) {
            (Ok(environment), Ok(())) => Ok(environment),

            (Ok(mut environment), Err(error)) => {
                let _ = environment.destroy(ctx);

                Err(error)
            }

            (Err(error), _) => Err(error),
        }
    }

    pub fn new(
        ctx: &mut RenderContext<'_>,
        source: TextureId,
        config: IblConfig,
    ) -> EngineResult<Self> {
        if !config.is_valid()
            || config.environment_size > ctx.max_cubemap_size()
            || config.irradiance_size > ctx.max_cubemap_size()
            || config.prefilter_size > ctx.max_cubemap_size()
            || config.brdf_size > ctx.max_texture_size()
            || ctx.max_fragment_texture_units() <= Self::BRDF_UNIT
        {
            return Err(EngineError::InvalidIblConfig);
        }

        if !ctx.texture_format(source)?.is_hdr() {
            return Err(EngineError::InvalidTextureFormat);
        }

        let mut environment = Self {
            config,
            environment: None,
            irradiance: None,
            prefilter: None,
            brdf_lut: None,
        };

        match environment.generate(ctx, source) {
            Ok(()) => Ok(environment),

            Err(error) => {
                let _ = environment.destroy(ctx);

                Err(error)
            }
        }
    }

    fn generate(&mut self, ctx: &mut RenderContext<'_>, source: TextureId) -> EngineResult<()> {
        self.environment = Some(ctx.create_empty_cubemap(
            self.config.environment_size,
            TextureFormat::Rgba16F,
            TextureConfig::cubemap_mipmap(),
        )?);

        self.irradiance = Some(ctx.create_empty_cubemap(
            self.config.irradiance_size,
            TextureFormat::Rgba16F,
            TextureConfig::cubemap(),
        )?);

        self.prefilter = Some(ctx.create_empty_cubemap(
            self.config.prefilter_size,
            TextureFormat::Rgba16F,
            TextureConfig::cubemap_mipmap(),
        )?);

        self.brdf_lut = Some(ctx.create_empty_texture_2d(
            self.config.brdf_size,
            self.config.brdf_size,
            TextureFormat::Rg16F,
            TextureConfig::render_target(),
        )?);

        self.generate_environment(ctx, source)?;
        self.generate_irradiance(ctx)?;
        self.generate_prefilter(ctx)?;
        self.generate_brdf(ctx)?;

        Ok(())
    }

    fn generate_environment(
        &self,
        ctx: &mut RenderContext<'_>,
        source: TextureId,
    ) -> EngineResult<()> {
        let shader = ctx.create_compute_shader(ENVIRONMENT_SHADER)?;

        let result = (|| {
            ctx.unbind_sampler(0)?;
            ctx.bind_texture(source, 0)?;

            ctx.bind_cubemap_image(self.environment()?, 0, 0)?;

            let groups = self.config.environment_size.div_ceil(8);

            ctx.dispatch_compute(shader, groups, groups, 6)?;

            ctx.image_memory_barrier()?;

            ctx.generate_cubemap_mipmaps(self.environment()?)
        })();

        let image_cleanup = ctx.unbind_image(0);
        let texture_cleanup = ctx.unbind_texture(0);
        let shader_cleanup = ctx.delete_compute_shader(shader);

        result
            .and(image_cleanup)
            .and(texture_cleanup)
            .and(shader_cleanup)
    }

    fn generate_irradiance(&self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let shader = ctx.create_compute_shader(IRRADIANCE_SHADER)?;

        let result = (|| {
            ctx.bind_cubemap(self.environment()?, 0)?;

            ctx.bind_cubemap_image(self.irradiance()?, 0, 0)?;

            let groups = self.config.irradiance_size.div_ceil(8);

            ctx.dispatch_compute(shader, groups, groups, 6)?;

            ctx.image_memory_barrier()
        })();

        let image_cleanup = ctx.unbind_image(0);
        let texture_cleanup = ctx.unbind_cubemap(0);
        let shader_cleanup = ctx.delete_compute_shader(shader);

        result
            .and(image_cleanup)
            .and(texture_cleanup)
            .and(shader_cleanup)
    }

    fn generate_prefilter(&self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let shader = ctx.create_compute_shader(PREFILTER_SHADER)?;

        let result = (|| {
            ctx.bind_cubemap(self.environment()?, 0)?;

            let levels = self.config.prefilter_mip_levels();

            for level in 0..levels {
                let size = (self.config.prefilter_size >> level).max(1);

                let roughness = level as f32 / (levels - 1) as f32;

                ctx.set_compute_uniform_float(shader, "uRoughness", roughness)?;

                ctx.bind_cubemap_image(self.prefilter()?, 0, level)?;

                let groups = size.div_ceil(8);

                ctx.dispatch_compute(shader, groups, groups, 6)?;

                ctx.image_memory_barrier()?;
            }

            Ok(())
        })();

        let image_cleanup = ctx.unbind_image(0);
        let texture_cleanup = ctx.unbind_cubemap(0);
        let shader_cleanup = ctx.delete_compute_shader(shader);

        result
            .and(image_cleanup)
            .and(texture_cleanup)
            .and(shader_cleanup)
    }

    fn generate_brdf(&self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        let shader = ctx.create_compute_shader(BRDF_SHADER)?;

        let result = (|| {
            ctx.bind_texture_image(self.brdf_lut()?, 0)?;

            let groups = self.config.brdf_size.div_ceil(8);

            ctx.dispatch_compute(shader, groups, groups, 1)?;

            ctx.image_memory_barrier()
        })();

        let image_cleanup = ctx.unbind_image(0);
        let shader_cleanup = ctx.delete_compute_shader(shader);

        result.and(image_cleanup).and(shader_cleanup)
    }

    pub fn config(&self) -> IblConfig {
        self.config
    }

    pub fn environment(&self) -> EngineResult<CubemapId> {
        self.environment.ok_or(EngineError::IblEnvironmentDestroyed)
    }

    pub fn irradiance(&self) -> EngineResult<CubemapId> {
        self.irradiance.ok_or(EngineError::IblEnvironmentDestroyed)
    }

    pub fn prefilter(&self) -> EngineResult<CubemapId> {
        self.prefilter.ok_or(EngineError::IblEnvironmentDestroyed)
    }

    pub fn brdf_lut(&self) -> EngineResult<TextureId> {
        self.brdf_lut.ok_or(EngineError::IblEnvironmentDestroyed)
    }

    pub fn is_valid(&self) -> bool {
        self.environment.is_some()
            && self.irradiance.is_some()
            && self.prefilter.is_some()
            && self.brdf_lut.is_some()
    }

    pub fn max_reflection_lod(&self) -> f32 {
        self.config.prefilter_mip_levels() as f32 - 1.0
    }

    pub fn apply(
        &self,
        ctx: &mut RenderContext<'_>,
        shader: ShaderId,
        intensity: f32,
    ) -> EngineResult<()> {
        if !self.is_valid() {
            return Err(EngineError::IblEnvironmentDestroyed);
        }

        if !intensity.is_finite() || intensity < 0.0 {
            return Err(EngineError::InvalidIblConfig);
        }

        ctx.bind_cubemap(self.irradiance()?, Self::IRRADIANCE_UNIT)?;

        ctx.bind_cubemap(self.prefilter()?, Self::PREFILTER_UNIT)?;

        ctx.unbind_sampler(Self::BRDF_UNIT)?;

        ctx.bind_texture(self.brdf_lut()?, Self::BRDF_UNIT)?;

        ctx.set_uniform_int(shader, "uIrradianceMap", Self::IRRADIANCE_UNIT as i32)?;

        ctx.set_uniform_int(shader, "uPrefilterMap", Self::PREFILTER_UNIT as i32)?;

        ctx.set_uniform_int(shader, "uBrdfLut", Self::BRDF_UNIT as i32)?;

        ctx.set_uniform_float(shader, "uMaxReflectionLod", self.max_reflection_lod())?;

        ctx.set_uniform_float(shader, "uIblIntensity", intensity)?;

        ctx.set_uniform_bool(shader, "uIblEnabled", true)
    }

    pub fn destroy(&mut self, ctx: &mut RenderContext<'_>) -> EngineResult<()> {
        if let Some(texture) = self.brdf_lut {
            ctx.delete_texture(texture)?;
            self.brdf_lut = None;
        }

        if let Some(cubemap) = self.prefilter {
            ctx.delete_cubemap(cubemap)?;
            self.prefilter = None;
        }

        if let Some(cubemap) = self.irradiance {
            ctx.delete_cubemap(cubemap)?;
            self.irradiance = None;
        }

        if let Some(cubemap) = self.environment {
            ctx.delete_cubemap(cubemap)?;
            self.environment = None;
        }

        Ok(())
    }
}
