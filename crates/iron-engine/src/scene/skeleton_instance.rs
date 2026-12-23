use super::{ComponentScene, EntityId};
use crate::{EngineError, EngineResult, Skeleton, SkeletonPose};

pub struct SkeletonInstance {
    skeleton: Skeleton,
    parent: Option<EntityId>,
    entities: Vec<EntityId>,
}
impl SkeletonInstance {
    pub fn entities(&self) -> &[EntityId] {
        &self.entities
    }
    fn parent_of(&self, i: usize) -> Option<EntityId> {
        self.skeleton.bones()[i]
            .parent
            .map(|p| self.entities[p])
            .or(self.parent)
    }
}

impl ComponentScene {
    pub fn instantiate_skeleton(
        &mut self,
        skeleton: &Skeleton,
        parent: Option<EntityId>,
    ) -> EngineResult<SkeletonInstance> {
        if parent.is_some_and(|id| self.entity(id).is_none()) {
            return Err(EngineError("Unknown skeleton parent".into()));
        }
        let entities = skeleton
            .bones()
            .iter()
            .map(|bone| self.create_entity(&bone.name))
            .collect();
        let instance = SkeletonInstance {
            skeleton: skeleton.clone(),
            parent,
            entities,
        };
        for (i, &id) in instance.entities.iter().enumerate() {
            self.set_parent(id, instance.parent_of(i))?;
            self.set_transform(id, skeleton.bones()[i].bind_local)?;
        }
        Ok(instance)
    }
    pub fn apply_pose(
        &mut self,
        instance: &SkeletonInstance,
        pose: &SkeletonPose,
    ) -> EngineResult<()> {
        if !instance.skeleton.same_rig(pose.skeleton()) {
            return Err(EngineError("Incompatible skeleton pose".into()));
        }
        for (i, &id) in instance.entities.iter().enumerate() {
            if self
                .entity(id)
                .is_none_or(|e| e.parent() != instance.parent_of(i))
            {
                return Err(EngineError("Skeleton instance hierarchy changed".into()));
            }
        }
        for (&id, &local) in instance.entities.iter().zip(pose.local_transforms()) {
            self.set_transform(id, local)?;
        }
        Ok(())
    }
}
