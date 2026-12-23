use super::*;
use crate::{Matrix4, Quaternion, Transform, Vector3};

fn bone(name: &str, parent: Option<usize>) -> Bone {
    Bone {
        name: name.into(),
        parent,
        bind_local: Transform::from_position(Vector3::new(1., 0., 0.)),
    }
}
fn rig() -> Skeleton {
    Skeleton::new(vec![bone("tip", Some(1)), bone("root", None)]).unwrap()
}
fn track() -> BoneTrack {
    BoneTrack {
        bone: 1,
        interpolation: Interpolation::Linear,
        keys: vec![
            Keyframe {
                time: 0.,
                local: Transform::IDENTITY,
            },
            Keyframe {
                time: 2.,
                local: Transform::new(
                    Vector3::new(2., 0., 0.),
                    Quaternion::from_rotation_z(std::f32::consts::FRAC_PI_2),
                    Vector3::new(3., 1., 1.),
                ),
            },
        ],
    }
}
#[test]
fn parent_first_sampling_preserves_indices() {
    let s = rig();
    assert_eq!(s.bone_index("tip"), Some(0));
    let mut pose = SkeletonPose::new(&s.clone());
    let clip = AnimationClip::new(&s, 2., vec![track()]).unwrap();
    clip.sample(1., PlaybackMode::Once, &mut pose).unwrap();
    let d = std::f32::consts::SQRT_2;
    assert!(
        pose.global_matrices()[0]
            .transform_point_3d(Vector3::ZERO)
            .approx_eq(Vector3::new(1. + d, d, 0.), 1e-5)
    );
    pose.reset();
    assert_eq!(pose.global_matrices(), s.bind_matrices());
}
#[test]
fn inverse_bind_reverses_nested_transforms() {
    let mut root = bone("root", None);
    root.bind_local = track().keys[1].local;
    let s = Skeleton::new(vec![bone("child", Some(1)), root]).unwrap();
    assert!(
        (s.bind_matrices()[0] * s.inverse_bind_matrices()[0]).approx_eq(Matrix4::IDENTITY, 1e-5)
    );
}
#[test]
fn step_boundaries_and_negative_loop() {
    let s = rig();
    let mut t = track();
    t.interpolation = Interpolation::Step;
    t.keys[1].time = 1.;
    let clip = AnimationClip::new(&s, 2., vec![t]).unwrap();
    let mut pose = SkeletonPose::new(&s);
    for (time, mode, x) in [
        (-1., PlaybackMode::Once, 0.),
        (0.9, PlaybackMode::Once, 0.),
        (1., PlaybackMode::Once, 2.),
        (3., PlaybackMode::Once, 2.),
        (-1., PlaybackMode::Loop, 2.),
        (2., PlaybackMode::Loop, 0.),
    ] {
        clip.sample(time, mode, &mut pose).unwrap();
        assert_eq!(pose.local_transforms()[1].position.x, x);
    }
}
#[test]
fn invalid_rigs_and_tracks_are_rejected() {
    for bones in [
        vec![],
        vec![bone("a", Some(1))],
        vec![bone("a", Some(1)), bone("b", Some(0))],
        vec![bone("a", None), bone("a", None)],
    ] {
        assert!(Skeleton::new(bones).is_err());
    }
    let s = rig();
    assert!(AnimationClip::new(&s, 2., vec![track(), track()]).is_err());
    for time in [f32::NAN, -1., 0., 3.] {
        let mut t = track();
        t.keys[1].time = time;
        assert!(AnimationClip::new(&s, 2., vec![t]).is_err());
    }
}
#[test]
fn failed_sampling_is_atomic() {
    let s = rig();
    let mut t = track();
    t.keys[1].local.scale.x = -1.;
    let clip = AnimationClip::new(&s, 2., vec![t]).unwrap();
    let mut pose = SkeletonPose::new(&s);
    assert!(
        clip.sample(0., PlaybackMode::Once, &mut SkeletonPose::new(&rig()))
            .is_err()
    );
    for time in [1., f32::NAN] {
        assert!(clip.sample(time, PlaybackMode::Once, &mut pose).is_err());
        assert_eq!(pose.global_matrices(), s.bind_matrices());
        assert_eq!(pose.local_transforms()[1], s.bones()[1].bind_local);
    }
}
