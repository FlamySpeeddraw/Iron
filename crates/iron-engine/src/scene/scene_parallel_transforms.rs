use std::collections::HashSet;

use crate::{EngineError, EngineResult, Matrix4, Parallel};

use super::{EntityId, Scene};

struct TransformTask {
    entity: EntityId,
    parent_world: Matrix4,
    local: Matrix4,
}

struct TransformResult {
    entity: EntityId,
    world: Matrix4,
}

pub(super) struct SceneParallelTransforms;

impl SceneParallelTransforms {
    pub(super) fn update(scene: &mut Scene) -> EngineResult<()> {
        let entity_count = scene.entities().count();

        let mut current: Vec<(EntityId, Matrix4)> = scene
            .root_entities()
            .map(|entity| (entity.id(), Matrix4::IDENTITY))
            .collect();

        let mut visited = HashSet::with_capacity(entity_count);

        while !current.is_empty() {
            let mut tasks = Vec::with_capacity(current.len());

            for (id, parent_world) in current.drain(..) {
                if !visited.insert(id) {
                    return Err(EngineError::SceneHierarchyCycle);
                }

                let entity = scene.entity(id).ok_or(EngineError::InvalidEntity)?;

                if !entity.transform().local().is_valid() {
                    return Err(EngineError::InvalidSceneTransform);
                }

                tasks.push(TransformTask {
                    entity: id,
                    parent_world,
                    local: entity.transform().local_matrix(),
                });
            }

            let results = match scene.threading() {
                Some(threading) if threading.should_parallelize_transforms(tasks.len()) => {
                    Parallel::map(threading.jobs(), tasks, Self::calculate).map_err(|error| {
                        eprintln!("[Scene Threading] {error}");
                        EngineError::InvalidSceneTransform
                    })?
                }

                _ => tasks.into_iter().map(Self::calculate).collect(),
            };

            for result in results {
                if !result.world.is_finite() {
                    return Err(EngineError::InvalidSceneTransform);
                }

                let entity = scene
                    .entity_mut(result.entity)
                    .ok_or(EngineError::InvalidEntity)?;

                entity.transform_mut().set_world_matrix(result.world);

                current.extend(entity.children().iter().map(|&child| (child, result.world)));
            }
        }

        if visited.len() != entity_count {
            return Err(EngineError::SceneHierarchyCycle);
        }

        Ok(())
    }

    fn calculate(task: TransformTask) -> TransformResult {
        TransformResult {
            entity: task.entity,
            world: task.parent_world * task.local,
        }
    }
}
