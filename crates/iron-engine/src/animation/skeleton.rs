use crate::{EngineError, EngineResult, Matrix4, Transform};
use std::{collections::HashSet, sync::Arc};

#[derive(Debug, Clone)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub bind_local: Transform,
}

#[derive(Debug)]
struct Rig {
    bones: Vec<Bone>,
    order: Vec<usize>,
    bind: Vec<Matrix4>,
    inverse: Vec<Matrix4>,
}

#[derive(Debug, Clone)]
pub struct Skeleton(Arc<Rig>);

impl Skeleton {
    pub fn new(mut bones: Vec<Bone>) -> EngineResult<Self> {
        let count = bones.len();
        if count == 0 {
            return Err(EngineError("Empty skeleton".into()));
        }
        let mut names = HashSet::with_capacity(count);
        for bone in &mut bones {
            if bone.name.trim().is_empty() || !names.insert(bone.name.as_str()) {
                return Err(EngineError("Expected distinct nonempty bone names".into()));
            }
            if bone.parent.is_some_and(|p| p >= count) {
                return Err(EngineError("Bone parent out of bounds".into()));
            }
            bone.bind_local = validated(bone.bind_local)?;
        }
        let order = hierarchy_order(&bones)?;
        let mut bind = vec![Matrix4::IDENTITY; count];
        let mut inverse = vec![Matrix4::IDENTITY; count];
        for &i in &order {
            let bone = &bones[i];
            let local = bone.bind_local.to_matrix();
            let inv = bone
                .bind_local
                .try_inverse_matrix()
                .ok_or_else(|| EngineError("Non-invertible bind transform".into()))?;
            bind[i] = bone.parent.map_or(local, |parent| bind[parent] * local);
            inverse[i] = bone.parent.map_or(inv, |parent| inv * inverse[parent]);
            if !bind[i].is_finite() || !inverse[i].is_finite() {
                return Err(EngineError("Bind hierarchy overflow".into()));
            }
        }
        Ok(Self(Arc::new(Rig {
            bones,
            order,
            bind,
            inverse,
        })))
    }
    pub fn bones(&self) -> &[Bone] {
        &self.0.bones
    }
    pub fn bone_index(&self, name: &str) -> Option<usize> {
        self.bones().iter().position(|b| b.name == name)
    }
    pub fn bind_matrices(&self) -> &[Matrix4] {
        &self.0.bind
    }
    pub fn inverse_bind_matrices(&self) -> &[Matrix4] {
        &self.0.inverse
    }
    pub(crate) fn same_rig(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    pub(super) fn order(&self) -> &[usize] {
        &self.0.order
    }
}

pub(super) fn validated(mut local: Transform) -> EngineResult<Transform> {
    if !local.is_invertible() {
        return Err(EngineError("Invalid bone transform".into()));
    }
    local.rotation = local.rotation.normalized();
    Ok(local)
}

fn hierarchy_order(bones: &[Bone]) -> EngineResult<Vec<usize>> {
    let mut order = Vec::with_capacity(bones.len());
    let mut seen = vec![false; bones.len()];
    let mut path = Vec::new();
    let mut complete = vec![false; bones.len()];
    for start in 0..bones.len() {
        let mut current = Some(start);
        while let Some(i) = current {
            if complete[i] {
                break;
            }
            if seen[i] {
                return Err(EngineError("Bone hierarchy cycle".into()));
            }
            seen[i] = true;
            path.push(i);
            current = bones[i].parent;
        }
        while let Some(i) = path.pop() {
            complete[i] = true;
            order.push(i);
        }
    }
    Ok(order)
}
