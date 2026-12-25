mod cascades;
pub use cascades::{
    CASCADE_COUNT, CascadeConfig, SHADOW_RESOLUTION, ShadowCascade, shadow_cascades,
};
mod spatial;
pub use spatial::{SpatialIndex, SpatialObject, SpatialPartition, SpatialStats};
mod lod;
mod occlusion;
pub use lod::{LodChain, LodLevel, LodMetric};
mod preparation;
mod scene_jobs;
pub use preparation::ScenePreparationStats;
mod scene_threading;
mod scene_threading_config;
pub use scene_threading::SceneThreading;
pub use scene_threading_config::SceneThreadingConfig;
mod component_scene;
mod skeleton_instance;
pub use skeleton_instance::SkeletonInstance;
mod components;
mod decal;
mod entity;
mod entity_id;
mod fog;
mod lighting;
mod particles;
pub use component_scene::ComponentScene;
pub use components::{CameraComponent, LightComponent, ModelComponent, TransformComponent};
pub use decal::{Decal, DecalShape, MAX_DECALS};
pub use entity::Entity;
pub use entity_id::EntityId;
pub use fog::{FogShape, FogVolume, MAX_FOG_VOLUMES};
pub use particles::{MAX_PARTICLE_EMITTERS, MAX_PARTICLES, ParticleEmitter};
mod mesh;
mod terrain;
pub use terrain::Terrain;
mod morph;
pub use morph::{MorphDelta, MorphTarget};
mod renderer;
pub use mesh::{Mesh, Vertex, VertexWeights};
mod quality;
pub use quality::{GraphicsQuality, QualityFallback, QualitySelection};
pub use renderer::{AnimatedInstances, SceneRenderer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawMode {
    Direct,
    Indirect,
    GpuDriven,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Material {
    pub albedo: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub emission: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub mesh: usize,
    pub position: [f32; 3],
    pub scale: f32,
    pub yaw: f32,
    pub material: Material,
}

pub struct Scene {
    pub instances: Vec<Instance>,
    pub camera: crate::Camera,
    pub sun: [f32; 3],
    pub intensity: f32,
    pub exposure: f32,
    pub bloom: f32,
    pub shadows: bool,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            instances: Vec::new(),
            camera: {
                let mut camera = crate::Camera::default();
                camera.set_position(crate::Vector3::new(0., 0., 5.));
                camera
            },
            sun: [-0.5, 0.8, 0.6],
            intensity: 4.,
            exposure: 1.,
            bloom: 0.18,
            shadows: true,
        }
    }
}
#[cfg(test)]
mod component_tests;
#[cfg(test)]
mod scene_threading_tests;
