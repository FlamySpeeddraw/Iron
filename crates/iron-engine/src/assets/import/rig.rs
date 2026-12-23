use super::{EngineResult, data::check, err};
use crate::{Bone, Matrix4, Quaternion, Skeleton, Transform, Vector3};
use gltf::accessor::{DataType, Dimensions};
use std::{collections::HashSet, sync::Arc};

pub struct ImportedSkin {
    pub name: Option<String>,
    pub root: Option<usize>,
    pub joints: Arc<[(usize, Matrix4)]>,
}

pub(super) fn skeleton(doc: &gltf::Document) -> EngineResult<Skeleton> {
    let mut bones = Vec::new();
    let mut names = HashSet::new();
    for node in doc.nodes() {
        let bind_local = match node.transform() {
            gltf::scene::Transform::Matrix { matrix } => {
                Transform::from_matrix(Matrix4::from_cols_array(matrix))
                    .ok_or_else(|| err("Non-TRS node transform"))?
            }
            gltf::scene::Transform::Decomposed {
                translation,
                rotation,
                scale,
            } => Transform::new(
                Vector3::from_array(translation),
                Quaternion::from_array(rotation),
                Vector3::from_array(scale),
            ),
        };
        let mut name = node
            .name()
            .filter(|n| !n.trim().is_empty())
            .map_or_else(|| format!("Node {}", node.index()), str::to_owned);
        while !names.insert(name.clone()) {
            name.push_str(&format!("#{}", node.index()));
        }
        bones.push(Bone {
            name,
            bind_local,
            parent: None,
        });
    }
    for node in doc.nodes() {
        for child in node.children() {
            if bones[child.index()].parent.replace(node.index()).is_some() {
                return Err(err("Multiple parents for node"));
            }
        }
    }
    Skeleton::new(bones)
}

pub(super) fn skin(s: gltf::Skin<'_>, buffers: &[Vec<u8>]) -> EngineResult<ImportedSkin> {
    let count = s.joints().len();
    let mut used = HashSet::new();
    if count == 0 || s.joints().any(|j| !used.insert(j.index())) {
        return Err(err("Expected unique skin joints"));
    }
    let mut inverse = if let Some(a) = s.inverse_bind_matrices() {
        check(&a, Dimensions::Mat4, &[DataType::F32])?;
        if a.count() != count {
            return Err(err("Wrong number of inverse bind matrices"));
        }
        Some(
            s.reader(|b| Some(&buffers[b.index()]))
                .read_inverse_bind_matrices()
                .ok_or_else(|| err("Invalid inverse bind matrices"))?,
        )
    } else {
        None
    };
    let mut joints = Vec::with_capacity(count);
    for joint in s.joints() {
        let matrix = match &mut inverse {
            None => Matrix4::IDENTITY,
            Some(iter) => Matrix4::from_cols_array(
                iter.next()
                    .ok_or_else(|| err("Missing inverse bind matrix"))?,
            ),
        };
        if !matrix.is_affine() || matrix.try_inverse().is_none() {
            return Err(err("Invalid inverse bind matrix"));
        }
        joints.push((joint.index(), matrix));
    }
    Ok(ImportedSkin {
        name: s.name().map(str::to_owned),
        root: s.skeleton().map(|n| n.index()),
        joints: joints.into(),
    })
}
