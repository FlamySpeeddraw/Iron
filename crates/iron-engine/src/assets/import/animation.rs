use super::{EngineResult, data::check, err};
use crate::{
    AnimationClip, BoneTrack, Interpolation, Keyframe, Quaternion, Skeleton, TrackChannel, Vector3,
};
use gltf::{
    accessor::{DataType, Dimensions},
    animation::{Property, util::ReadOutputs},
};

pub struct ImportedAnimation {
    pub name: Option<String>,
    pub clip: AnimationClip,
}
pub(super) fn animation(
    a: gltf::Animation<'_>,
    buffers: &[Vec<u8>],
    rig: &Skeleton,
) -> EngineResult<ImportedAnimation> {
    let mut duration = 0f32;
    let mut tracks = Vec::new();
    for channel in a.channels() {
        let sampler = channel.sampler();
        let bone = channel.target().node().index();
        let interpolation = match sampler.interpolation() {
            gltf::animation::Interpolation::Linear => Interpolation::Linear,
            gltf::animation::Interpolation::Step => Interpolation::Step,
            _ => return Err(err("Cubic spline animation is unsupported")),
        };
        let property = channel.target().property();
        let dims = match property {
            Property::Rotation => Dimensions::Vec4,
            Property::Translation | Property::Scale => Dimensions::Vec3,
            _ => return Err(err("Morph weight animation is unsupported")),
        };
        check(&sampler.input(), Dimensions::Scalar, &[DataType::F32])?;
        check(&sampler.output(), dims, &[DataType::F32])?;
        if sampler.input().count() != sampler.output().count() {
            return Err(err("Animation input/output count mismatch"));
        }
        let reader = channel.reader(|b| Some(&buffers[b.index()]));
        let mut keys: Vec<_> = reader
            .read_inputs()
            .ok_or_else(|| err("Invalid animation times"))?
            .map(|time| Keyframe {
                time,
                local: rig.bones()[bone].bind_local,
            })
            .collect();
        let kind = match reader
            .read_outputs()
            .ok_or_else(|| err("Missing animation values"))?
        {
            ReadOutputs::Translations(values) => {
                for (k, v) in keys.iter_mut().zip(values) {
                    k.local.position = Vector3::from_array(v);
                }
                TrackChannel::Translation
            }
            ReadOutputs::Rotations(values) => {
                for (k, v) in keys.iter_mut().zip(values.into_f32()) {
                    k.local.rotation = Quaternion::from_array(v);
                }
                TrackChannel::Rotation
            }
            ReadOutputs::Scales(values) => {
                for (k, v) in keys.iter_mut().zip(values) {
                    k.local.scale = Vector3::from_array(v);
                }
                TrackChannel::Scale
            }
            _ => return Err(err("Unsupported animation property")),
        };
        duration = duration.max(keys.last().ok_or_else(|| err("Empty animation"))?.time);
        tracks.push((
            BoneTrack {
                bone,
                keys,
                interpolation,
            },
            kind,
        ));
    }
    Ok(ImportedAnimation {
        name: a.name().map(str::to_owned),
        clip: AnimationClip::from_channels(rig, duration, tracks)?,
    })
}
