use super::{
    CASCADE_COUNT, CascadeConfig, DrawMode, Mesh, SHADOW_RESOLUTION, Scene, ShadowCascade, cascades,
};
use crate::{
    EngineError, EngineResult,
    backend::{ComputeStage, Draw, FrameProgram, FrameResources, GraphicsStage, RendererBackend},
};

const SHADOW_PIXELS: usize = CASCADE_COUNT * SHADOW_RESOLUTION * SHADOW_RESOLUTION;
const FRAME_WORDS: usize = 40;
const LIGHT_START: usize = FRAME_WORDS + cascades::PARAM_WORDS;
const DECAL_START: usize = LIGHT_START + super::lighting::MAX_LIGHTS * 16;
pub(super) const HEADER: usize =
    DECAL_START + 24 + super::MAX_DECALS * 20 + super::MAX_FOG_VOLUMES * 16;
fn push(words: &mut Vec<[u8; 4]>, values: [f32; 4]) {
    words.extend(values.map(f32::to_ne_bytes));
}

mod animated_instances;
mod indices;
mod morphing;
mod skinning;
mod temporal;
pub use animated_instances::AnimatedInstances;

enum Path {
    Particles,
    Forward,
    Deferred,
    Ssao,
    Ssr,
    Taa,
    MotionBlur,
    DepthOfField,
    VolumetricLighting,
    GlobalIllumination,
    Tiled(f32),
    Clustered(f32),
}
pub struct SceneRenderer {
    indirect: Option<[f32; 4]>,
    particles: Option<super::particles::ParticleFrame>,
    fog: Vec<super::fog::PackedFog>,
    volume: Option<[f32; 3]>,
    lens: Option<[f32; 2]>,
    temporal: Option<Box<temporal::Temporal>>,
    ssr_steps: u32,
    ssr: Option<[f32; 3]>,
    ssao: Option<[f32; 3]>,
    decals: Vec<super::decal::PackedDecal>,
    threshold: Option<f32>,
    opacity: Vec<f32>,
    resources: FrameResources,
    mode: DrawMode,
    capacity: usize,
    count: u32,
    meshes: std::sync::Arc<[[f32; 4]]>,
    threading: Option<super::SceneThreading>,
    cpu_culling: bool,
    cascade_config: CascadeConfig,
    cascades: Option<[ShadowCascade; CASCADE_COUNT]>,
    spatial: Option<Box<super::SpatialIndex>>,
    spatial_ready: bool,
    occlusion: Option<super::occlusion::Occlusion>,
    lod: Option<Box<super::lod::LodSystem>>,
    stats: super::ScenePreparationStats,
    skinning: skinning::Skinning,
    morphing: morphing::Morphing,
    indexed_draw: Option<Draw>,
    words: Vec<[u8; 4]>,
}

impl SceneRenderer {
    pub fn set_decals(&mut self, decals: &[super::Decal]) -> EngineResult<()> {
        if decals.len() > super::MAX_DECALS {
            return Err(EngineError(format!(
                "Scene exceeds {} decals",
                super::MAX_DECALS
            )));
        }
        let mut packed = [[[0.; 4]; 5]; super::MAX_DECALS];
        for (out, d) in packed.iter_mut().zip(decals) {
            *out = d.encode()?;
        }
        self.decals.clear();
        self.decals.extend_from_slice(&packed[..decals.len()]);
        Ok(())
    }
    /// Adjusts active shadow resolution without reallocating the GPU buffer.
    pub fn set_shadow_resolution(&mut self, resolution: usize) -> EngineResult<()> {
        self.set_cascade_config(CascadeConfig {
            resolution,
            ..self.cascade_config
        })
    }

    pub fn set_cascade_config(&mut self, config: CascadeConfig) -> EngineResult<()> {
        if !config.is_valid() {
            return Err(EngineError("Invalid shadow cascade configuration".into()));
        }
        self.cascade_config = config;
        Ok(())
    }

    pub fn cascades(&self) -> Option<&[ShadowCascade; CASCADE_COUNT]> {
        self.cascades.as_ref()
    }

    pub fn set_spatial_partition(&mut self, partition: Option<super::SpatialPartition>) {
        if self.spatial.as_ref().map(|index| index.partition()) != partition {
            self.spatial = partition.map(|kind| Box::new(super::SpatialIndex::new(kind)));
            self.spatial_ready = false;
        }
    }

    pub fn spatial_index(&self) -> Option<&super::SpatialIndex> {
        self.spatial.as_deref().filter(|_| self.spatial_ready)
    }

    pub fn set_lod(&mut self, mesh: usize, chain: Option<super::LodChain>) -> EngineResult<()> {
        if chain.as_ref().is_some_and(|c| {
            self.skinning.contains(mesh) || c.levels.iter().any(|l| self.skinning.contains(l.mesh))
        }) {
            return Err(EngineError(
                "Skinned LOD chains require synchronized bounds".into(),
            ));
        }
        self.lod.get_or_insert_with(Default::default).configure(
            std::sync::Arc::make_mut(&mut self.meshes),
            mesh,
            chain,
        )
    }

    pub fn reset_lod_history(&mut self) {
        if let Some(lod) = &mut self.lod {
            lod.reset();
        }
    }

    pub fn instance_lod(&self, index: usize) -> Option<usize> {
        self.lod.as_ref()?.level(super::lod::Key::Instance(index))
    }

    pub fn model_lod(&self, entity: super::EntityId) -> Option<usize> {
        self.lod.as_ref()?.level(super::lod::Key::Entity(entity))
    }

    pub fn set_threading(&mut self, threading: Option<super::SceneThreading>) {
        self.threading = threading;
    }
    pub fn set_occlusion_culling(&mut self, enabled: bool) -> EngineResult<()> {
        if let Some(state) = &mut self.occlusion {
            state.enabled = enabled;
        } else if enabled {
            return Err(EngineError(
                "Occlusion requires a marked opaque mesh".into(),
            ));
        }
        Ok(())
    }

    pub fn set_cpu_culling(&mut self, enabled: bool) -> EngineResult<()> {
        if enabled && self.mode == DrawMode::GpuDriven {
            return Err(EngineError(
                "GPU-driven rendering already performs culling".into(),
            ));
        }
        self.cpu_culling = enabled;
        Ok(())
    }
    pub fn preparation_stats(&self) -> super::ScenePreparationStats {
        self.stats
    }

    pub fn new(
        backend: &mut dyn RendererBackend,
        mesh: &Mesh,
        capacity: usize,
        mode: DrawMode,
    ) -> EngineResult<Self> {
        Self::with_environment(backend, mesh, capacity, mode, None)
    }
    pub fn with_environment(
        backend: &mut dyn RendererBackend,
        mesh: &Mesh,
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::from_meshes(backend, &[mesh], capacity, mode, environment)
    }
    pub fn from_meshes(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Forward,
        )
    }
    pub fn deferred(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Deferred,
        )
    }

    pub fn deferred_ssao(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Ssao,
        )
    }
    pub fn with_particles(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            DrawMode::GpuDriven,
            environment,
            None,
            Path::Particles,
        )
    }
    pub fn update_particles(
        &mut self,
        backend: &mut dyn RendererBackend,
        components: &mut super::ComponentScene,
        delta_seconds: f32,
    ) -> EngineResult<()> {
        if self.particles.is_none() || !delta_seconds.is_finite() || delta_seconds < 0. {
            return Err(EngineError(
                "Expected particle graph and finite nonnegative frame duration".into(),
            ));
        }
        self.prepare_components(backend, components, delta_seconds)
    }
    pub fn particle_draw_offset(&self) -> Option<usize> {
        self.particles
            .as_ref()
            .map(|_| (HEADER + 4 * (self.capacity * 7 + super::particles::INPUT_ROWS)) * 4)
    }
    pub fn deferred_global_illumination(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::GlobalIllumination,
        )
    }
    pub fn set_global_illumination(
        &mut self,
        distance: f32,
        thickness: f32,
        strength: f32,
        rays: u32,
    ) -> EngineResult<()> {
        if !distance.is_finite()
            || distance <= 0.
            || !thickness.is_finite()
            || thickness <= 0.
            || !(0.0..=1.0).contains(&strength)
            || !(1..=16).contains(&rays)
        {
            return Err(EngineError("Invalid diffuse GI parameters".into()));
        }
        let params = self.indirect.as_mut().ok_or_else(|| {
            EngineError("Diffuse GI requires the global illumination graph".into())
        })?;
        let next = [distance, thickness, strength, rays as f32];
        if *params != next {
            *params = next;
            self.reset_history();
        }
        Ok(())
    }
    pub fn deferred_volumetric_lighting(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::VolumetricLighting,
        )
    }
    pub fn set_fog_volumes(&mut self, volumes: &[super::FogVolume]) -> EngineResult<()> {
        if self.volume.is_none() {
            return Err(EngineError(
                "Fog volumes require the volumetric lighting graph".into(),
            ));
        }
        if volumes.len() > super::MAX_FOG_VOLUMES {
            return Err(EngineError(format!(
                "Scene exceeds {} fog volumes",
                super::MAX_FOG_VOLUMES
            )));
        }
        let mut packed = [[[0.; 4]; 4]; super::MAX_FOG_VOLUMES];
        let mut count = 0;
        for volume in volumes {
            let item = volume.encode()?;
            if item[2..].iter().flatten().any(|&v| v > 0.) {
                packed[count] = item;
                count += 1;
            }
        }
        if self.fog != packed[..count] {
            self.fog.clear();
            self.fog.extend_from_slice(&packed[..count]);
            self.reset_history();
        }
        Ok(())
    }
    pub fn set_volumetric_lighting(
        &mut self,
        extinction: f32,
        anisotropy: f32,
        max_distance: f32,
    ) -> EngineResult<()> {
        if !extinction.is_finite()
            || extinction < 0.
            || !(-0.95..=0.95).contains(&anisotropy)
            || !max_distance.is_finite()
            || max_distance <= 0.
        {
            return Err(EngineError("Invalid volumetric lighting parameters".into()));
        }
        let params = self.volume.as_mut().ok_or_else(|| {
            EngineError("Volumetric lighting requires the volumetric graph".into())
        })?;
        let next = [extinction, anisotropy, max_distance];
        if *params != next {
            *params = next;
            self.reset_history();
        }
        Ok(())
    }
    pub fn deferred_depth_of_field(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::DepthOfField,
        )
    }
    pub fn set_depth_of_field(
        &mut self,
        focus_distance: f32,
        aperture_diameter: f32,
    ) -> EngineResult<()> {
        if !focus_distance.is_finite()
            || focus_distance <= 0.
            || !aperture_diameter.is_finite()
            || aperture_diameter < 0.
        {
            return Err(EngineError(
                "Invalid focus distance or aperture diameter".into(),
            ));
        }
        let lens = self.lens.as_mut().ok_or_else(|| {
            EngineError("Depth of field requires the depth of field graph".into())
        })?;
        *lens = [focus_distance, aperture_diameter];
        Ok(())
    }
    pub fn deferred_motion_blur(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::MotionBlur,
        )
    }
    pub fn set_motion_blur(&mut self, shutter_fraction: f32) -> EngineResult<()> {
        if !(0.0..=1.0).contains(&shutter_fraction) {
            return Err(EngineError("Invalid motion blur shutter fraction".into()));
        }
        let shutter = self
            .temporal
            .as_mut()
            .and_then(|state| state.shutter.as_mut())
            .ok_or_else(|| EngineError("Motion blur requires the motion blur graph".into()))?;
        *shutter = shutter_fraction;
        Ok(())
    }
    pub fn deferred_taa(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Taa,
        )
    }
    pub fn set_taa(&mut self, enabled: bool) -> EngineResult<()> {
        let state = self
            .temporal
            .as_mut()
            .ok_or_else(|| EngineError("TAA requires the temporal graph".into()))?;
        if enabled != state.enabled {
            state.enabled = enabled;
            state.reset();
        }
        Ok(())
    }
    pub fn reset_history(&mut self) {
        if let Some(state) = self.temporal.as_mut() {
            state.reset();
        }
    }
    pub fn deferred_ssr(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Ssr,
        )
    }
    /// Ray-marching steps per screen-space reflection (8..=256, default 80).
    pub fn set_ssr_steps(&mut self, steps: u32) -> EngineResult<()> {
        if self.ssr.is_none() {
            return Err(EngineError("SSR requires the deferred SSR graph".into()));
        }
        if !(8..=256).contains(&steps) {
            return Err(EngineError("Invalid SSR step count".into()));
        }
        self.ssr_steps = steps;
        Ok(())
    }

    pub fn set_ssr(&mut self, distance: f32, thickness: f32, strength: f32) -> EngineResult<()> {
        let settings = self
            .ssr
            .as_mut()
            .ok_or_else(|| EngineError("SSR requires the deferred SSR graph".into()))?;
        if !distance.is_finite()
            || distance <= 0.
            || !thickness.is_finite()
            || thickness <= 0.
            || !(0.0..=1.0).contains(&strength)
        {
            return Err(EngineError("Invalid SSR parameters".into()));
        }
        *settings = [distance, thickness, strength];
        Ok(())
    }
    pub fn set_ssao(&mut self, radius: f32, bias: f32, strength: f32) -> EngineResult<()> {
        let params = self
            .ssao
            .as_mut()
            .ok_or_else(|| EngineError("SSAO requires the deferred SSAO graph".into()))?;
        if !radius.is_finite()
            || radius <= 0.
            || !(0.0..1.).contains(&bias)
            || !strength.is_finite()
            || strength < 0.
        {
            return Err(EngineError("Invalid SSAO parameters".into()));
        }
        *params = [radius, bias, strength];
        Ok(())
    }
    pub fn forward_plus(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
        threshold: f32,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Tiled(threshold),
        )
    }
    pub fn clustered(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
        threshold: f32,
    ) -> EngineResult<Self> {
        Self::build(
            backend,
            meshes,
            capacity,
            mode,
            environment,
            None,
            Path::Clustered(threshold),
        )
    }
    pub fn set_screen_door_opacity(&mut self, values: &[f32]) -> EngineResult<()> {
        if self.threshold.is_none()
            || values.len() > self.capacity
            || values.iter().any(|v| !(0.0..=1.0).contains(v))
        {
            return Err(EngineError("Invalid Forward+ opacity".into()));
        }
        self.opacity.clear();
        self.opacity.extend_from_slice(values);
        Ok(())
    }
    pub fn update_lit(
        &mut self,
        backend: &mut dyn RendererBackend,
        scene: &Scene,
        lights: &[super::LightComponent],
    ) -> EngineResult<()> {
        for light in lights {
            if !match light {
                super::LightComponent::Point(l) => l.is_valid(),
                super::LightComponent::Spot(l) => l.is_valid(),
                super::LightComponent::Directional(l) => l.is_valid(),
            } {
                return Err(EngineError("Invalid scene light".into()));
            }
        }
        if let Some(state) = &mut self.particles {
            state.emitters.clear();
            state.dt = 0.;
        }
        self.update_frame(backend, scene, &scene.camera, lights, &[], &[])
    }
    fn build(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&crate::EnvironmentMap>,
        animation: Option<&str>,
        path: Path,
    ) -> EngineResult<Self> {
        use crate::backend::ScenePasses;
        let gi = matches!(path, Path::GlobalIllumination);
        let volume = gi || matches!(path, Path::VolumetricLighting);
        let dof = volume || matches!(path, Path::DepthOfField);
        let blur = dof || matches!(path, Path::MotionBlur);
        let taa = blur || matches!(path, Path::Taa);
        let ssr = taa || matches!(path, Path::Ssr);
        let ssao = ssr || matches!(path, Path::Ssao);
        let deferred = ssao || matches!(path, Path::Deferred);
        let clustered = matches!(path, Path::Clustered(_));
        let slices = if clustered { 16u32 } else { 1 };
        let threshold = if let Path::Tiled(t) | Path::Clustered(t) = path {
            if !t.is_finite() || t < 0. {
                return Err(EngineError("Invalid light threshold".into()));
            }
            Some(t)
        } else {
            None
        };
        let tiled = threshold.is_some();
        let count = meshes
            .iter()
            .map(|m| m.draw_count())
            .max()
            .ok_or_else(|| EngineError("Scene requires a mesh".into()))?;
        let mut ranges = Vec::with_capacity(meshes.len());
        let mut total = 0u32;
        for mesh in meshes {
            let len = mesh.draw_count() as u32;
            ranges.push([f32::from_bits(total), f32::from_bits(len), mesh.radius, 0.]);
            total = total
                .checked_add(len)
                .ok_or_else(|| EngineError("Mesh address overflow".into()))?;
        }
        if capacity > u32::MAX as usize {
            return Err(EngineError("Too many instances".into()));
        }
        let particles = matches!(path, Path::Particles);
        let particle_start = capacity as u64 * 7 + super::particles::INPUT_ROWS as u64;
        let mesh_start = if particles {
            particle_start + super::particles::STATE_ROWS as u64
        } else {
            capacity as u64 * 7
        } + if taa { 6 + capacity as u64 * 6 } else { 0 };
        let palette_start = mesh_start;
        let skin_rows =
            meshes
                .iter()
                .filter_map(|m| m.skin.as_ref())
                .try_fold(0u64, |rows, skin| {
                    rows.checked_add(skin.len() as u64 * 4)
                        .filter(|&n| n <= u32::MAX as u64)
                        .ok_or_else(|| EngineError("Skin palette address overflow".into()))
                })?;
        let (morph_rows, delta_rows) = morphing::Morphing::layout(meshes)?;
        let palette_rows = skin_rows + morph_rows;
        if palette_rows > 0 && (particles || animation.is_some()) {
            return Err(EngineError(
                "Mesh deformation requires a scene mesh pass".into(),
            ));
        }
        let mesh_start = mesh_start + palette_rows * if taa { 2 } else { 1 };
        let influence_rows = meshes
            .iter()
            .filter(|m| m.skin.is_some())
            .map(|m| m.vertex_count() as u64 * 2)
            .sum::<u64>();
        let layout = indices::IndexLayout::new(meshes, total);
        let index_start = mesh_start + layout.vertices * 2;
        let index_bits = layout.bits;
        let native_index = layout.bits != 0
            && layout.vertices <= 1 << 24
            && meshes.len() == 1
            && matches!(path, Path::Forward)
            && mode == DrawMode::GpuDriven
            && animation.is_none()
            && backend.supports_indexed_indirect();
        let env_start = index_start + layout.rows;
        let has_env = environment.is_some();
        let scene_size = HEADER as u64
            + (influence_rows + delta_rows) * 4
            + env_start * 4
            + environment.map_or(0, |e| e.pixels.len() as u64 * 4);
        let shadow_words = if animation.is_some() {
            4
        } else {
            SHADOW_PIXELS
        };
        let size = scene_size
            + shadow_words as u64
            + if tiled {
                576 * u64::from(slices) * super::lighting::MAX_LIGHTS.div_ceil(32) as u64
            } else {
                0
            };
        let jobs = if animation.is_some() {
            capacity as u64
        } else {
            (capacity as u64).saturating_mul((count / 3) as u64)
        };
        if capacity == 0 || size > u32::MAX as u64 / 4 || jobs > u32::MAX as u64 {
            return Err(EngineError(
                "Scene capacity exceeds addressing limits".into(),
            ));
        }
        let morphing = morphing::Morphing::new(
            meshes,
            (palette_start + skin_rows) as usize,
            morph_rows as usize,
        );
        let mut skinning = skinning::Skinning::new(meshes, palette_start as usize)?;
        for (i, m) in meshes.iter().enumerate() {
            if let Some(skin) = &m.skin
                && skin.palette.is_some()
            {
                ranges[i][2] = skinning.initialize(i, &skin.skeleton)?;
            }
        }
        let data_count = (scene_size - HEADER as u64) / 4;
        let fog_count = super::MAX_FOG_VOLUMES;
        let decal_count = super::MAX_DECALS;
        let light_count = super::lighting::MAX_LIGHTS;
        let pool = super::MAX_PARTICLES;
        let emitters = super::MAX_PARTICLE_EMITTERS;
        let constants = format!(
            "const INDEX_START:u32={index_start}u;const INDEX_BITS:u32={index_bits}u;const NATIVE_INDEX:bool={native_index};const ENV_START:u32={env_start}u;const HAS_ENV:bool={has_env};const PALETTE_ROWS:u32={palette_rows}u;const MORPH_ROWS:u32={morph_rows}u;const SKIN_ROWS:u32={skin_rows}u;const PARTICLES:bool={particles};const POOL:u32={pool}u;const EMITTERS:u32={emitters}u;const PARTICLE_START:u32={particle_start}u;const FOG_COUNT:u32={fog_count}u; const MESH_START:u32={mesh_start}u; const DECAL_COUNT:u32={decal_count}u; const LIGHT_COUNT:u32={light_count}u; const SLICES:u32={slices}u; const TILED:bool={tiled};\nconst DATA_COUNT:u32={data_count}u;\nconst SHADOW_SIZE:u32={SHADOW_RESOLUTION}u;\n"
        );
        let shared = include_str!("shared.wgsl");
        let read = include_str!("read.wgsl");
        let storage = include_str!("storage.wgsl");
        if deferred && (capacity > 1 << 24 || count / 3 > 1 << 24) {
            return Err(EngineError("G-buffer index exceeds float precision".into()));
        }
        let vertex = [
            constants.as_str(),
            read,
            shared,
            if deferred {
                include_str!("geometry.wgsl")
            } else {
                include_str!("mesh.wgsl")
            },if deferred{""}else if particles{include_str!("particle_vertex.wgsl")}else{"@vertex fn main(@builtin(vertex_index) v:u32,@builtin(instance_index) index:u32)->Output{return mesh_vertex(v,index);}\n"},
        ]
        .concat();
        let sky = include_str!("sky.wgsl");
        let reconstruction = include_str!("reconstruct.wgsl");
        let light_sampling = include_str!("light_sampling.wgsl");
        let pbr = [
            constants.as_str(),
            read,
            shared,
            sky,
            if tiled {include_str!("tile_read.wgsl")}else{"fn light_mask(pixel:vec2<f32>,p:vec3<f32>,word:u32)->u32{return 0xffffffffu;} fn covered(pixel:vec2<f32>,i:u32)->bool{return true;}\n"},
            include_str!("decals.wgsl"),include_str!("environment_sample.wgsl"), light_sampling,include_str!("pbr.wgsl"),
            if deferred {include_str!("sky_sample.wgsl")}else{""}, if deferred { reconstruction }else{""},
            if ssao {include_str!("ssao_filter.wgsl")}else if deferred {"fn visibility_at(pixel:vec2<i32>)->f32{return 1.0;}\n"}else{""},
            if deferred {
                include_str!("lighting.wgsl")
            } else {
                include_str!("forward.wgsl")
            },
        ]
        .concat();
        let fragment = if deferred {
            include_str!("gbuffer.wgsl")
        } else {
            &pbr
        };
        let compute = [
            constants.as_str(),
            storage,
            shared,
            sky,
            include_str!("environment.wgsl"),
            include_str!("cull.wgsl"),
            animation.unwrap_or_default(),
            if animation.is_some() {
                include_str!("animated.wgsl")
            } else {
                include_str!("prepare.wgsl")
            },
        ]
        .concat();
        let program = FrameProgram {
            compute: &compute,
            vertex: &vertex,
            fragment,
            image_size: [128, 64],
            buffer_bytes: size as usize * 4,
            workgroups: [(capacity as u32).max(8192).div_ceil(64), 1, 1],
        };
        let composite = include_str!("tone.wgsl");
        if animation.is_some() {
            backend.prepare_hdr(&program, program.hdr_graph()?, composite)?;
        } else {
            let shader = [
                constants.as_str(),
                storage,
                shared,
                include_str!("shadows.wgsl"),
            ]
            .concat();
            let tiles = if tiled {
                [constants.as_str(), storage, include_str!("tiles.wgsl")].concat()
            } else {
                String::new()
            };
            let simulation = if particles {
                [constants.as_str(), storage, include_str!("particles.wgsl")].concat()
            } else {
                String::new()
            };
            let stages = [
                ComputeStage {
                    name: "CascadedShadows",
                    shader: &shader,
                    workgroups: [(jobs as u32).div_ceil(64), 1, 1],
                },
                ComputeStage {
                    name: if particles {
                        "Particles"
                    } else if clustered {
                        "ClusterLights"
                    } else {
                        "TileLights"
                    },
                    shader: if particles { &simulation } else { &tiles },
                    workgroups: if particles { [1; 3] } else { [9, 1, slices] },
                },
            ];
            let stages = &stages[..1 + usize::from(tiled || particles)];
            let layout = match path {
                Path::Particles => {
                    ScenePasses::Forward(Some((HEADER + 4 * particle_start as usize) * 4))
                }
                Path::Ssao => ScenePasses::Ssao,
                Path::Ssr => ScenePasses::Ssr,
                Path::Taa => ScenePasses::Taa,
                Path::MotionBlur => ScenePasses::MotionBlur,
                Path::DepthOfField => ScenePasses::DepthOfField,
                Path::VolumetricLighting => ScenePasses::VolumetricLighting,
                Path::GlobalIllumination => ScenePasses::GlobalIllumination,
                Path::Deferred => ScenePasses::Deferred,
                _ => ScenePasses::Forward(None),
            };
            let graph = program.build_graph(stages, true, false, layout)?;
            let ao = if ssao {
                [
                    constants.as_str(),
                    read,
                    shared,
                    reconstruction,
                    include_str!("ssao.wgsl"),
                ]
                .concat()
            } else {
                String::new()
            };
            let screen_pass = |shader: &str| {
                [
                    constants.as_str(),
                    read,
                    shared,
                    sky,
                    include_str!("sky_sample.wgsl"),
                    include_str!("environment_sample.wgsl"),
                    include_str!("decals.wgsl"),
                    reconstruction,
                    include_str!("screen_ray.wgsl"),
                    shader,
                ]
                .concat()
            };
            let reflection = if ssr {
                screen_pass(include_str!("ssr.wgsl"))
            } else {
                String::new()
            };
            let indirect = if gi {
                screen_pass(include_str!("diffuse_gi.wgsl"))
            } else {
                String::new()
            };
            let filter_gi = GraphicsStage {
                name: "FilterGI",
                fragment: include_str!("filter_gi.wgsl"),
            };
            let bounce = GraphicsStage {
                name: "DiffuseGI",
                fragment: &indirect,
            };
            let ray = include_str!("volume_ray.wgsl");
            let scattering = if volume {
                [
                    constants.as_str(),
                    read,
                    shared,
                    reconstruction,
                    light_sampling,
                    ray,
                    include_str!("fog.wgsl"),
                    include_str!("volumetric_lighting.wgsl"),
                ]
                .concat()
            } else {
                String::new()
            };
            let volumetric = GraphicsStage {
                name: "VolumetricLighting",
                fragment: &scattering,
            };
            let vectors = if taa {
                [
                    constants.as_str(),
                    read,
                    shared,
                    reconstruction,
                    ray,
                    include_str!("velocity.wgsl"),
                ]
                .concat()
            } else {
                String::new()
            };
            let velocity = GraphicsStage {
                name: "Velocity",
                fragment: &vectors,
            };
            let filter = if blur {
                [constants.as_str(), read, include_str!("motion_blur.wgsl")].concat()
            } else {
                String::new()
            };
            let motion_blur = GraphicsStage {
                name: "MotionBlur",
                fragment: &filter,
            };
            let resolve = if taa {
                [constants.as_str(), read, shared, include_str!("taa.wgsl")].concat()
            } else {
                String::new()
            };
            let temporal = GraphicsStage {
                name: "TAA",
                fragment: &resolve,
            };
            let occlusion = GraphicsStage {
                name: "SSAO",
                fragment: &ao,
            };
            let lighting = GraphicsStage {
                name: "Lighting",
                fragment: &pbr,
            };
            let reflections = GraphicsStage {
                name: "SSR",
                fragment: &reflection,
            };
            let composite = GraphicsStage {
                name: "Composite",
                fragment: composite,
            };
            let coc = if dof {
                [
                    constants.as_str(),
                    read,
                    shared,
                    reconstruction,
                    include_str!("circle_of_confusion.wgsl"),
                ]
                .concat()
            } else {
                String::new()
            };
            let lens = if dof {
                [
                    constants.as_str(),
                    read,
                    include_str!("depth_of_field.wgsl"),
                ]
                .concat()
            } else {
                String::new()
            };
            let circle = GraphicsStage {
                name: "CircleOfConfusion",
                fragment: &coc,
            };
            let focus = GraphicsStage {
                name: "DepthOfField",
                fragment: &lens,
            };
            let passes: &[GraphicsStage<'_>] = match layout {
                ScenePasses::Forward(_) => &[composite],
                ScenePasses::Deferred => &[lighting, composite],
                ScenePasses::Ssao => &[occlusion, lighting, composite],
                ScenePasses::Ssr => &[occlusion, lighting, reflections, composite],
                ScenePasses::Taa => &[
                    occlusion,
                    lighting,
                    reflections,
                    velocity,
                    temporal,
                    composite,
                ],
                ScenePasses::GlobalIllumination => &[
                    occlusion,
                    lighting,
                    bounce,
                    filter_gi,
                    reflections,
                    volumetric,
                    velocity,
                    temporal,
                    motion_blur,
                    circle,
                    focus,
                    composite,
                ],
                ScenePasses::VolumetricLighting => &[
                    occlusion,
                    lighting,
                    reflections,
                    volumetric,
                    velocity,
                    temporal,
                    motion_blur,
                    circle,
                    focus,
                    composite,
                ],
                ScenePasses::DepthOfField => &[
                    occlusion,
                    lighting,
                    reflections,
                    velocity,
                    temporal,
                    motion_blur,
                    circle,
                    focus,
                    composite,
                ],
                ScenePasses::MotionBlur => &[
                    occlusion,
                    lighting,
                    reflections,
                    velocity,
                    temporal,
                    motion_blur,
                    composite,
                ],
            };
            backend.prepare_render_graph(&program, graph, stages, passes)?;
        }
        let resources = backend
            .resources()
            .ok_or_else(|| EngineError("Missing scene resources".into()))?;
        let mut words = vec![[0u8; 4]; HEADER + mesh_start as usize * 4];
        words.reserve_exact(scene_size as usize - words.len());
        let mut delta = (data_count - delta_rows) as u32;
        let mut influence = delta - influence_rows as u32;
        for mesh in meshes {
            for v in &mesh.vertices {
                let [x, y, z] = v.position;
                let target = if mesh.morphs.is_empty() {
                    0
                } else {
                    let start = delta;
                    delta += 2 * mesh.morphs.len() as u32;
                    start
                };
                push(&mut words, [x, y, z, f32::from_bits(target)]);
                let [x, y, z] = v.normal;
                let address = if mesh.skin.is_some() {
                    influence += 2;
                    influence - 2
                } else {
                    0
                };
                push(&mut words, [x, y, z, f32::from_bits(address)]);
            }
        }
        layout.append(meshes, &mut words);
        if let Some(map) = environment {
            for &pixel in &map.pixels {
                push(&mut words, pixel);
            }
        }
        skinning.influences(meshes, &mut words);
        morphing.write_deltas(meshes, &mut words);
        debug_assert_eq!(words.len(), scene_size as usize);
        backend.write_storage(words.as_flattened())?;
        words.truncate(HEADER + capacity * 24);
        words.shrink_to_fit();
        Ok(Self {
            particles: particles.then(Default::default),
            fog: Vec::new(),
            indirect: gi.then_some([6., 0.25, 1., 4.]),
            volume: volume.then_some([0.025, 0.35, 80.]),
            lens: dof.then_some([10., 0.2]),
            temporal: taa.then(|| Box::new(temporal::Temporal::new(blur))),
            ssr_steps: 80,
            ssr: ssr.then_some([30., 0.25, 1.]),
            ssao: ssao.then_some([2., 0.04, 2.]),
            decals: Vec::new(),
            threshold,
            opacity: Vec::new(),
            resources,
            mode,
            capacity,
            count: count as u32,
            occlusion: super::occlusion::Occlusion::new(meshes, &ranges),
            meshes: ranges.into(),
            threading: None,
            cpu_culling: false,
            cascade_config: Default::default(),
            cascades: None,
            spatial: None,
            spatial_ready: false,
            lod: None,
            stats: Default::default(),
            skinning,
            morphing,
            indexed_draw: native_index.then(|| layout.draw(index_start)),
            words,
        })
    }
    pub fn update(&mut self, backend: &mut dyn RendererBackend, scene: &Scene) -> EngineResult<()> {
        if let Some(state) = &mut self.particles {
            state.emitters.clear();
            state.dt = 0.;
        }
        self.update_frame(backend, scene, &scene.camera, &[], &[], &[])
    }
    pub fn update_components(
        &mut self,
        backend: &mut dyn RendererBackend,
        components: &mut super::ComponentScene,
    ) -> EngineResult<()> {
        self.prepare_components(backend, components, 0.)
    }
    fn prepare_components(
        &mut self,
        backend: &mut dyn RendererBackend,
        components: &mut super::ComponentScene,
        dt: f32,
    ) -> EngineResult<()> {
        components.update_transforms(self.threading.as_ref())?;
        if let Some(state) = &mut self.particles {
            state.dt = dt;
            std::mem::swap(&mut state.emitters, &mut components.emitters);
            components.emitters.clear();
        } else if !components.emitters.is_empty() {
            return Err(EngineError(
                "Particle emitters require the particle graph".into(),
            ));
        }
        self.update_frame(
            backend,
            &components.scene,
            components.view.as_ref().unwrap_or(&components.scene.camera),
            &components.lights,
            &components.models,
            &components.model_ids,
        )?;
        self.stats.parallel_transforms = components.parallel_transform_count();
        Ok(())
    }
    pub fn render_components(
        &mut self,
        backend: &mut dyn RendererBackend,
        components: &mut super::ComponentScene,
    ) -> EngineResult<bool> {
        self.update_components(backend, components)?;
        backend.submit()
    }
    fn update_frame(
        &mut self,
        backend: &mut dyn RendererBackend,
        scene: &Scene,
        camera: &crate::Camera,
        lights: &[super::LightComponent],
        models: &[(super::ModelComponent, crate::Matrix4)],
        ids: &[super::EntityId],
    ) -> EngineResult<()> {
        if backend.resources() != Some(self.resources) {
            return Err(EngineError("Scene resources are stale or foreign".into()));
        }
        let n = scene.instances.len() + models.len();
        let fallback = [super::LightComponent::directional(
            crate::Vector3::from_array(scene.sun),
            scene.intensity,
        )];
        let lights = if lights.is_empty() {
            &fallback[..]
        } else {
            lights
        };
        let primary = super::lighting::primary(lights);
        let (shadow_index, sun) =
            primary.map_or((-1., [0., 1., 0.]), |(i, d)| (i as f32, d.to_array()));
        if lights.len() > super::lighting::MAX_LIGHTS
            || n > self.capacity
            || sun.iter().map(|x| x * x).sum::<f32>() < 1e-6
        {
            return Err(EngineError("Invalid scene size or light direction".into()));
        }
        let [w, h] = backend.extent();
        let gpu = self.mode == DrawMode::GpuDriven;
        let occlusion = self.occlusion.as_mut().filter(|o| o.enabled);
        let occlusion_enabled = occlusion.is_some();
        let cpu = self.cpu_culling || (!gpu && occlusion.is_some());
        let words = &mut self.words;
        words.clear();
        words.extend(
            [
                self.count,
                if gpu { 0 } else { n as u32 },
                0,
                0,
                if self.indexed_draw.is_some() {
                    0
                } else {
                    n as u32
                },
                self.capacity as u32,
                if cpu {
                    2
                } else if gpu && occlusion.is_some() {
                    3
                } else {
                    gpu as u32
                },
                (scene.shadows && primary.is_some()) as u32,
            ]
            .map(u32::to_ne_bytes),
        );
        let mut camera = camera.clone();
        camera.resize(w.max(1), h.max(1));
        let crate::Vector3 { x, y, z } = camera.position();
        push(
            words,
            [
                x,
                y,
                z,
                if self.threshold.is_some() {
                    camera.projection().far()
                } else {
                    w.max(1) as f32 / h.max(1) as f32
                },
            ],
        );
        let [x, y, z] = if self.threshold.is_some() || self.ssr.is_some() {
            camera.forward().to_array()
        } else {
            sun
        };
        push(words, [x, y, z, shadow_index]);
        push(
            words,
            [
                scene.exposure,
                scene.bloom,
                f32::from_bits(n as u32),
                lights.len() as f32,
            ],
        );
        words.extend(
            camera
                .view_projection_matrix()
                .to_array()
                .map(f32::to_ne_bytes),
        );
        push(
            words,
            [
                w.max(1) as f32,
                h.max(1) as f32,
                self.threshold.unwrap_or_default(),
                camera.projection().near(),
            ],
        );
        let cascades = if scene.shadows && primary.is_some() {
            let levels = cascades::shadow_cascades(
                &camera,
                crate::Vector3::from_array(sun),
                self.cascade_config,
            )?;
            cascades::write(words, &levels, &camera, self.cascade_config);
            Some(levels)
        } else {
            None
        };
        words.resize(LIGHT_START, [0; 4]);
        for light in lights {
            for row in super::lighting::encode(light)? {
                push(words, row);
            }
        }
        words.resize(DECAL_START, [0; 4]);
        let [radius, bias, strength] = self.ssao.unwrap_or_default();
        push(words, [self.decals.len() as f32, radius, bias, strength]);
        let [distance, thickness, weight] = self.ssr.unwrap_or_default();
        push(
            words,
            [
                distance,
                thickness,
                weight,
                f32::from(camera.projection().is_orthographic()),
            ],
        );
        let [focus, aperture] = self.lens.unwrap_or_default();
        push(words, [focus, aperture, self.ssr_steps as f32, 0.]);
        let [extinction, anisotropy, range] = self.volume.unwrap_or_default();
        let phase = if self.volume.is_some() && self.temporal.as_ref().is_some_and(|t| t.enabled) {
            (backend.statistics().submissions % 8) as f32 / 8.
        } else {
            0.
        };
        push(words, [extinction, anisotropy, range, phase]);
        push(words, self.indirect.unwrap_or_default());
        push(words, [self.fog.len() as f32, 0., 0., 0.]);
        for fog in &self.fog {
            for &row in fog {
                push(words, row);
            }
        }
        words.resize(DECAL_START + 24 + super::MAX_FOG_VOLUMES * 16, [0; 4]);
        for decal in &self.decals {
            for &row in decal {
                push(words, row);
            }
        }
        words.resize(HEADER, [0; 4]);
        if words[8..36]
            .iter()
            .any(|v| !f32::from_ne_bytes(*v).is_finite())
        {
            return Err(EngineError("Non-finite scene parameters".into()));
        }
        let culler = if cpu {
            Some(
                crate::FrustumCuller::new(&camera)
                    .ok_or_else(|| EngineError("Invalid camera frustum".into()))?,
            )
        } else {
            None
        };
        let jobs = self.threading.as_ref().and_then(|t| t.render_jobs(n));
        let mut stats = super::preparation::prepare(
            words,
            &self.meshes,
            &scene.instances,
            models,
            jobs,
            culler.filter(|_| self.spatial.is_none()),
            self.lod
                .as_mut()
                .and_then(|lod| lod.begin(&camera, h.max(1), ids, scene.instances.len())),
        )?;
        let vertices = self.lod.as_ref().map_or(self.count, |lod| {
            if lod.max_vertices == 0 {
                self.count
            } else {
                lod.max_vertices
            }
        });
        words[0] = vertices.to_ne_bytes();
        if let Some(index) = self.spatial.as_mut() {
            self.spatial_ready = false;
            index.update(&words[HEADER..], ids)?;
            if let Some(culler) = culler {
                stats.cpu_culled = index.cull(culler.frustum(), words);
            }
        }
        if let Some(state) = occlusion {
            stats.occluded = state.filter(
                camera.view_projection_matrix(),
                [w, h],
                words,
                n,
                gpu,
                self.spatial.as_deref_mut(),
            );
        }
        let visible = (n - stats.cpu_culled - stats.occluded) as u32;
        if !gpu {
            words[1] = visible.to_ne_bytes();
        }
        if self.threshold.is_some() {
            if occlusion_enabled && self.opacity.iter().any(|&a| a < 1.) {
                return Err(EngineError(
                    "Screen-door surfaces cannot be Hi-Z occluders".into(),
                ));
            }
            for (i, row) in words[HEADER..][..n * 24]
                .as_chunks_mut::<24>()
                .0
                .iter_mut()
                .enumerate()
            {
                row[19] = self.opacity.get(i).copied().unwrap_or(1.).to_ne_bytes();
            }
        }
        if let Some(state) = &self.particles {
            words.resize(HEADER + self.capacity * 28, [0; 4]);
            push(words, [state.dt, state.emitters.len() as f32, 0., 0.]);
            for emitter in &state.emitters {
                for &row in emitter {
                    push(words, row);
                }
            }
        }
        let submission = backend.statistics().submissions;
        if let Some(state) = self.temporal.as_mut() {
            state.prepare(words, self.capacity, n, ids, [w, h], submission);
        }
        self.skinning.append(words);
        self.morphing.append(words);
        let palette_words = (self.skinning.rows() + self.morphing.rows()) * 4;
        if let Some(state) = self.temporal.as_mut() {
            state.append_palette(words, palette_words);
        }
        backend.write_storage(words.as_flattened())?;
        backend.set_draw(match self.mode {
            DrawMode::Direct if visible > 0 => Draw::Direct {
                vertices,
                instances: visible,
            },
            _ => self.indexed_draw.unwrap_or(Draw::Indirect { offset: 0 }),
        })?;
        if let Some(state) = self.temporal.as_mut() {
            state.capture(words, n, ids, [w, h], submission, palette_words);
        }
        if let Some(lod) = &mut self.lod {
            lod.commit();
        }
        self.spatial_ready = self.spatial.is_some();
        self.cascades = cascades;
        self.stats = stats;
        Ok(())
    }
    pub fn render(
        &mut self,
        backend: &mut dyn RendererBackend,
        scene: &Scene,
    ) -> EngineResult<bool> {
        self.update(backend, scene)?;
        backend.submit()
    }
}
