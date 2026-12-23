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

fn constant(s: &Skeleton, x: f32) -> AnimationClip {
    let mut t = track();
    t.keys.truncate(1);
    t.keys[0].local.position.x = x;
    AnimationClip::new(s, 1., vec![t]).unwrap()
}
fn state(clip: &AnimationClip) -> AnimationState<'_> {
    AnimationState::new(BlendTree::new(clip, PlaybackMode::Once))
}
#[test]
fn nested_tree_reuses_inputs_and_changes_weights() {
    let s = rig();
    let a = constant(&s, 0.);
    let b = constant(&s, 8.);
    let mut tree = BlendTree::new(&a, PlaybackMode::Once);
    let right = tree.add_clip(&b, PlaybackMode::Once).unwrap();
    let first = tree.blend(0, right, 0.25).unwrap();
    assert!(tree.blend(8, 0, 1.).is_err());
    let root = tree.blend(first, right, 0.5).unwrap();
    let mut player = AnimationPlayer::new(AnimationState::new(tree));
    let mut pose = SkeletonPose::new(&s);
    assert!(player.set_node_weight(0, root, f32::NAN).is_err());
    for (weight, x) in [(0.5, 5.), (0., 2.), (1., 8.)] {
        player.set_node_weight(0, root, weight).unwrap();
        player.advance(0., &mut pose).unwrap();
        assert_eq!(pose.local_transforms()[1].position.x, x);
    }
}
#[test]
fn crossfade_advances_both_clocks_and_keeps_overshoot() {
    let s = rig();
    let a = AnimationClip::new(&s, 2., vec![track()]).unwrap();
    let b = constant(&s, 4.);
    let mut player = AnimationPlayer::new(state(&a));
    let target = player.add_state(state(&b)).unwrap();
    let mut pose = SkeletonPose::new(&s);
    player.advance(0.5, &mut pose).unwrap();
    player.transition_to(target, 1.).unwrap();
    assert!(player.transition_to(target, 1.).is_err());
    player.advance(0.5, &mut pose).unwrap();
    assert_eq!(pose.local_transforms()[1].position.x, 2.5);
    assert_eq!(player.current(), 0);
    player.advance(0.75, &mut pose).unwrap();
    assert_eq!(player.current(), target);
    assert_eq!(player.state(0).unwrap().time(), 1.5);
    assert_eq!(player.state(target).unwrap().time(), 1.25);
    assert_eq!(player.target(), None);
    player.transition_to(0, 0.).unwrap();
    player.advance(0., &mut pose).unwrap();
    assert_eq!(pose.local_transforms()[1], Transform::IDENTITY);
}
#[test]
fn ordered_layers_mask_local_transforms_before_hierarchy() {
    let s = rig();
    let base = constant(&s, 2.);
    let overlay = constant(&s, 10.);
    let mut player = AnimationPlayer::new(state(&base));
    let layer = |mask| AnimationLayer::new(BlendTree::new(&overlay, PlaybackMode::Once), mask, 0.5);
    assert!(layer(vec![1.]).is_err());
    assert!(layer(vec![1., -1.]).is_err());
    player.add_layer(layer(vec![0., 0.5]).unwrap()).unwrap();
    let top = player.add_layer(layer(vec![0., 1.]).unwrap()).unwrap();
    let mut pose = SkeletonPose::new(&s);
    for (factor, x) in [(0.5, 7.), (0., 4.)] {
        player.set_layer_weight(top, factor).unwrap();
        player.advance(1., &mut pose).unwrap();
        assert_eq!(pose.local_transforms()[1].position.x, x);
        assert_eq!(
            pose.global_matrices()[0]
                .transform_point_3d(Vector3::ZERO)
                .x,
            x + 1.
        );
    }
}
#[test]
fn invalid_fade_preserves_time_and_pose() {
    let s = rig();
    let a = constant(&s, 0.);
    let foreign = constant(&rig(), 1.);
    let mut t = track();
    t.keys.truncate(1);
    t.keys[0].local.scale.x = -1.;
    let b = AnimationClip::new(&s, 1., vec![t]).unwrap();
    let mut player = AnimationPlayer::new(state(&a));
    assert!(player.add_state(state(&foreign)).is_err());
    let id = player.add_state(state(&b)).unwrap();
    let mut pose = SkeletonPose::new(&s);
    assert!(player.transition_to(id, -1.).is_err());
    player.transition_to(id, 1.).unwrap();
    for dt in [f32::NAN, -1., 0.5] {
        assert!(player.advance(dt, &mut pose).is_err());
        assert_eq!(pose.global_matrices(), s.bind_matrices());
        assert_eq!(player.state(id).unwrap().time(), 0.);
    }
    player.advance(0.25, &mut pose).unwrap();
    assert_eq!(pose.local_transforms()[1].scale.x, 0.5);
    player.reset();
    assert_eq!(player.target(), None);
    assert_eq!(player.state(0).unwrap().time(), 0.);
}

#[test]
fn zero_weight_skips_singular_branch() {
    let s = rig();
    let a = constant(&s, 3.);
    let mut t = track();
    t.keys[1].local.scale.x = -1.;
    let b = AnimationClip::new(&s, 2., vec![t]).unwrap();
    let mut tree = BlendTree::new(&a, PlaybackMode::Once);
    let id = tree.add_clip(&b, PlaybackMode::Once).unwrap();
    let root = tree.blend(0, id, 0.).unwrap();
    let mut player = AnimationPlayer::new(AnimationState::new(tree));
    let mut pose = SkeletonPose::new(&s);
    player.advance(1., &mut pose).unwrap();
    player.set_node_weight(0, root, 1.).unwrap();
    assert!(player.advance(0., &mut pose).is_err());
    assert_eq!(pose.local_transforms()[1].position.x, 3.);
}
