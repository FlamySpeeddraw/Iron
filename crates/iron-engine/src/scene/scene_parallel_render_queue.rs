use std::{collections::HashMap, sync::Arc};

use crate::{
    Aabb, Camera, CullingStats, EngineError, EngineResult, FrustumCuller, MaterialId, Matrix4,
    MeshId, ModelId, Parallel, RenderCommand, RenderContext, RenderQueue, RenderState, ShaderId,
};

use super::Scene;

struct ModelPart {
    mesh: MeshId,
    material: MaterialId,
    shader: ShaderId,
    render_state: RenderState,
}

struct ModelSnapshot {
    bounds: Aabb,
    parts: Vec<ModelPart>,
}

struct RenderTask {
    model: Arc<ModelSnapshot>,
    world: Matrix4,
}

enum RenderTaskResult {
    Culled(usize),
    Visible(Vec<RenderCommand>),
}

pub(super) struct SceneParallelRenderQueue;

impl SceneParallelRenderQueue {
    pub(super) fn collect(
        scene: &Scene,
        ctx: &RenderContext<'_>,
        camera: &Camera,
        queue: &mut RenderQueue,
    ) -> EngineResult<CullingStats> {
        queue.clear();

        let mut cache = HashMap::<ModelId, Arc<ModelSnapshot>>::new();

        let mut tasks = Vec::new();

        for entity in scene.entities() {
            let Some(model) = entity.model() else {
                continue;
            };

            if !model.visible || !scene.is_entity_enabled(entity.id()) {
                continue;
            }

            let snapshot = match cache.entry(model.model) {
                std::collections::hash_map::Entry::Occupied(entry) => Arc::clone(entry.get()),

                std::collections::hash_map::Entry::Vacant(entry) => {
                    let snapshot = Arc::new(Self::snapshot_model(ctx, model.model)?);

                    entry.insert(Arc::clone(&snapshot));

                    snapshot
                }
            };

            tasks.push(RenderTask {
                model: snapshot,
                world: entity.transform().world_matrix(),
            });
        }

        let culler = if scene.frustum_culling_enabled() {
            FrustumCuller::new(camera)
        } else {
            None
        };

        let view = camera.view_matrix();

        let operation = move |task| Self::process(task, culler, view);

        let results = match scene.threading() {
            Some(threading) if threading.should_parallelize_render_queue(tasks.len()) => {
                Parallel::map(threading.jobs(), tasks, operation).map_err(|error| {
                    eprintln!("[Scene Threading] {error}");
                    EngineError::InvalidSceneTransform
                })?
            }

            _ => tasks.into_iter().map(operation).collect(),
        };

        let mut stats = CullingStats::new();

        for result in results {
            match result {
                RenderTaskResult::Culled(count) => {
                    stats.record_culled(count);
                }

                RenderTaskResult::Visible(commands) => {
                    let count = commands.len();

                    for command in commands {
                        if !queue.push(command) {
                            return Err(EngineError::InvalidSceneTransform);
                        }
                    }

                    stats.record_rendered(count);
                }
            }
        }

        Ok(stats)
    }

    fn snapshot_model(ctx: &RenderContext<'_>, id: ModelId) -> EngineResult<ModelSnapshot> {
        let bounds = ctx.model_bounds(id)?;
        let mesh_count = ctx.model_mesh_count(id)?;

        let mut parts = Vec::with_capacity(mesh_count);

        for index in 0..mesh_count {
            let (mesh, material) = ctx.model_part(id, index)?;

            parts.push(ModelPart {
                mesh,
                material,
                shader: ctx.material_shader(material)?,
                render_state: ctx.material_render_state(material)?,
            });
        }

        Ok(ModelSnapshot { bounds, parts })
    }

    fn process(task: RenderTask, culler: Option<FrustumCuller>, view: Matrix4) -> RenderTaskResult {
        if let Some(culler) = culler
            && culler.is_culled(task.model.bounds, task.world)
        {
            return RenderTaskResult::Culled(task.model.parts.len());
        }

        let center = task.world.transform_point_3d(task.model.bounds.center());

        let depth = -view.transform_point_3d(center).z;

        let commands = task
            .model
            .parts
            .iter()
            .map(|part| {
                RenderCommand::new(
                    part.mesh,
                    part.material,
                    part.shader,
                    task.world,
                    part.render_state,
                    depth,
                )
            })
            .collect();

        RenderTaskResult::Visible(commands)
    }
}
