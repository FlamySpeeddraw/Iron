use super::{BoneTrack, Skeleton};
use crate::{EngineError, EngineResult, Matrix4, Transform};

struct PoseData {
    locals: Vec<Transform>,
    globals: Vec<Matrix4>,
}

pub struct SkeletonPose {
    skeleton: Skeleton,
    current: PoseData,
    scratch: PoseData,
}

impl SkeletonPose {
    pub fn new(skeleton: &Skeleton) -> Self {
        let bind = || PoseData {
            locals: skeleton.bones().iter().map(|b| b.bind_local).collect(),
            globals: skeleton.bind_matrices().to_vec(),
        };
        Self {
            skeleton: skeleton.clone(),
            current: bind(),
            scratch: bind(),
        }
    }
    pub fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }
    pub fn local_transforms(&self) -> &[Transform] {
        &self.current.locals
    }
    pub fn global_matrices(&self) -> &[Matrix4] {
        &self.current.globals
    }
    pub fn reset(&mut self) {
        for (local, bone) in self.current.locals.iter_mut().zip(self.skeleton.bones()) {
            *local = bone.bind_local;
        }
        self.current
            .globals
            .copy_from_slice(self.skeleton.bind_matrices());
    }
    pub(super) fn evaluate(&mut self, tracks: &[BoneTrack], time: f32) -> EngineResult<()> {
        let bones = self.skeleton.bones();
        let data = &mut self.scratch;
        for (local, bone) in data.locals.iter_mut().zip(bones) {
            *local = bone.bind_local;
        }
        for track in tracks {
            data.locals[track.bone] = track.at(time)?;
        }
        for &i in self.skeleton.order() {
            let local = data.locals[i].to_matrix();
            let world = bones[i]
                .parent
                .map_or(local, |parent| data.globals[parent] * local);
            if !world.is_finite() {
                return Err(EngineError("Bone hierarchy overflow".into()));
            }
            data.globals[i] = world;
        }
        std::mem::swap(&mut self.current, &mut self.scratch);
        Ok(())
    }
}
