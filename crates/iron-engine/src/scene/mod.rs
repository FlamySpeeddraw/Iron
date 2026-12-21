pub mod components;

mod entity;
mod entity_id;
mod scene;
mod scene_parallel_render_queue;
mod scene_parallel_transforms;
mod scene_render_graph;
mod scene_renderer;
mod scene_threading;
mod scene_threading_config;

pub use components::{CameraComponent, LightComponent, ModelComponent, TransformComponent};

pub use entity::Entity;
pub use entity_id::EntityId;
pub use scene::Scene;
pub use scene_render_graph::SceneRenderGraph;
pub use scene_renderer::SceneRenderer;
pub use scene_threading::SceneThreading;
pub use scene_threading_config::SceneThreadingConfig;

#[cfg(test)]
mod scene_threading_tests;
