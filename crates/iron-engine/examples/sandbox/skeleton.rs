use super::*;
use engine::{AnimationLayer, AnimationPlayer, AnimationState, BlendTree, VertexWeights};

fn sleeve(skeleton: &Skeleton) -> EngineResult<Mesh> {
    let mut vertices = Vec::new();
    let mut influences = Vec::new();
    for row in 0..32 {
        for side in 0..16 {
            for (dx, dy) in [(0, 0), (0, 1), (1, 1), (0, 0), (1, 1), (1, 0)] {
                let angle = (side + dx) as f32 * std::f32::consts::TAU / 16.;
                let (z, x) = angle.sin_cos();
                let y = (row + dy) as f32 / 8. - 2.;
                let t = (y + 0.5).clamp(0., 1.);
                let radius = 0.22 + 0.05 * (1. - y.abs()).max(0.);
                vertices.push(Vertex {
                    position: [radius * x, y, radius * z],
                    normal: [x, 0., z],
                });
                influences.push(VertexWeights {
                    joints: [0, 1, 0, 0],
                    weights: [1. - t, t, 0., 0.],
                });
            }
        }
    }
    Mesh::new(vertices)?.with_skin(skeleton, influences)
}

use engine::{
    AnimationClip, Bone, BoneTrack, ComponentScene, Interpolation, Keyframe, ModelComponent,
    PlaybackMode, Quaternion, Skeleton, SkeletonPose, Transform,
};

fn arm() -> EngineResult<AnimationClip> {
    let joints = [
        ("Shoulder", None, -2., 0.9, -0.75),
        ("Elbow", Some(0), 2., -1.6, 1.35),
        ("Wrist", Some(1), 2., -0.65, 0.8),
    ];
    let skeleton = Skeleton::new(
        joints
            .iter()
            .map(|&(name, parent, y, _, _)| Bone {
                name: name.into(),
                parent,
                bind_local: Transform::from_position(Vector3::new(0., y, 0.)),
            })
            .collect(),
    )?;
    let tracks = joints
        .iter()
        .enumerate()
        .map(|(bone, &(_, _, _, left, right))| BoneTrack {
            bone,
            interpolation: Interpolation::Linear,
            keys: [0., left, 0., right, 0.]
                .into_iter()
                .enumerate()
                .map(|(frame, angle)| Keyframe {
                    time: frame as f32,
                    local: Transform {
                        rotation: Quaternion::from_rotation_z(angle),
                        ..skeleton.bones()[bone].bind_local
                    },
                })
                .collect(),
        })
        .collect();
    AnimationClip::new(&skeleton, 4., tracks)
}

pub(super) fn run(gpu: &mut VulkanBackend, verify: bool) -> EngineResult<()> {
    let clip = arm()?;
    let rig = clip.skeleton();
    let idle = AnimationClip::new(
        rig,
        1.,
        vec![BoneTrack {
            bone: 0,
            interpolation: Interpolation::Step,
            keys: vec![Keyframe {
                time: 0.,
                local: rig.bones()[0].bind_local,
            }],
        }],
    )?;
    let wrist = AnimationClip::new(
        rig,
        1.,
        vec![BoneTrack {
            bone: 2,
            interpolation: Interpolation::Linear,
            keys: [-1., 1., -1.]
                .into_iter()
                .enumerate()
                .map(|(i, angle)| Keyframe {
                    time: i as f32 * 0.5,
                    local: Transform {
                        rotation: Quaternion::from_rotation_z(angle),
                        ..rig.bones()[2].bind_local
                    },
                })
                .collect(),
        }],
    )?;
    let mut tree = BlendTree::new(&idle, PlaybackMode::Once);
    let motion = tree.add_clip(&clip, PlaybackMode::Loop)?;
    let amplitude = tree.blend(0, motion, 1.)?;
    let mut player = AnimationPlayer::new(AnimationState::new(tree));
    let rest = player.add_state(AnimationState::new(BlendTree::new(
        &idle,
        PlaybackMode::Once,
    )))?;
    let layer = player.add_layer(AnimationLayer::new(
        BlendTree::new(&wrist, PlaybackMode::Loop),
        vec![0., 0., 1.],
        0.,
    )?)?;
    let mut layered = false;
    let mut strength = 1.0f32;
    let mut pose = SkeletonPose::new(clip.skeleton());
    let mut scene = ComponentScene::new();
    scene.scene.shadows = false;
    let arm = scene.instantiate_skeleton(clip.skeleton(), None)?;
    let gold = Material {
        albedo: [1., 0.38, 0.025],
        metallic: 0.35,
        roughness: 0.3,
        emission: 0.4,
    };
    let blue = Material {
        albedo: [0.055, 0.32, 0.65],
        emission: 0.12,
        ..gold
    };
    for (bone, mesh, x, y, material) in [
        (0, 0, 0., 0., gold),
        (2, 0, 0., 0., gold),
        (0, 2, 0., 0.47, blue),
        (2, 2, 0., 0.36, blue),
        (2, 3, -0.38, 0.72, gold),
        (2, 3, 0.38, 0.72, gold),
    ] {
        let id = scene.create_entity("Arm part");
        scene.set_parent(id, Some(arm.entities()[bone]))?;
        scene.set_transform(id, Transform::from_position(Vector3::new(x, y, 0.)))?;
        scene
            .entity_mut(id)
            .unwrap()
            .set_model(ModelComponent::new(mesh, material));
    }
    let sleeve_id = scene.create_entity("Flexible sleeve");
    scene
        .entity_mut(sleeve_id)
        .unwrap()
        .set_model(ModelComponent::new(1, blue));
    let mut renderer = SceneRenderer::from_meshes(
        gpu,
        &[
            &box_mesh([0.32, 0.32, 0.37])?,
            &sleeve(clip.skeleton())?,
            &box_mesh([0.46, 0.12, 0.23])?,
            &box_mesh([0.08, 0.3, 0.16])?,
        ],
        7,
        DrawMode::GpuDriven,
        None,
    )?;
    let initial = || Controls {
        radius: 10.,
        azimuth: 0.,
        elevation: 0.12,
        ..Controls::default()
    };
    let mut controls = initial();
    let mut previous = Instant::now();
    let mut samples = Vec::new();
    println!(
        "F8 | B mouvement/repos | L poignet | 3/4 amplitude | Espace pause | 1/2 vitesse | souris orbite | molette zoom | R reset"
    );
    while verify || running(gpu) {
        let step = if verify {
            match samples.len() {
                4 => {
                    player.transition_to(rest, 1.)?;
                    player.set_layer_weight(layer, 1.)?;
                }
                6 => {
                    player.transition_to(0, 1.)?;
                    player.set_layer_weight(layer, 0.)?;
                }
                _ => {}
            }
            [0., 1., 3., 1., 0.5, 0.5, 1.][samples.len()]
        } else {
            let now = Instant::now();
            let dt = (now - previous).as_secs_f32().min(0.1);
            let input = gpu.input();
            controls.update(input, dt);
            previous = now;
            if input.is_key_pressed(Key::B) && player.target().is_none() {
                player.transition_to(if player.current() == 0 { rest } else { 0 }, 0.8)?;
            }
            if input.is_key_pressed(Key::L) {
                layered = !layered;
            }
            strength = (strength
                + dt * (f32::from(input.is_key_down(Key::Num4))
                    - f32::from(input.is_key_down(Key::Num3))))
            .clamp(0., 1.);
            if input.is_key_pressed(Key::R) {
                controls = initial();
                player.reset();
                layered = false;
                strength = 1.;
            }
            player.set_node_weight(0, amplitude, strength)?;
            player.set_layer_weight(layer, f32::from(layered))?;
            if controls.paused || input.is_key_pressed(Key::R) {
                0.
            } else {
                dt * controls.speed
            }
        };
        controls.camera(&mut scene.scene);
        player.advance(step, &mut pose)?;
        if verify && samples.len() == 4 {
            let locals = pose.local_transforms();
            for (bone, angle) in [0.225, -0.4, 1.].into_iter().enumerate() {
                assert!(
                    locals[bone]
                        .rotation
                        .approx_eq(Quaternion::from_rotation_z(angle), 1e-5)
                );
            }
        }
        renderer.set_skin_pose(1, &pose)?;
        scene.apply_pose(&arm, &pose)?;
        renderer.update_components(gpu, &mut scene)?;
        if verify {
            samples.push(
                gpu.submit_sample()?
                    .ok_or_else(|| BackendError("Missing skeleton sample".into()))?,
            );
            if samples.len() == 7 {
                println!("F8 skeleton pixels {samples:?}");
                assert!(samples[0][2] > samples[1][2]);
                assert_eq!(samples[0], samples[2]);
                assert_eq!(samples[1], samples[3]);
                assert_eq!(samples[0], samples[5]);
                assert_eq!(samples[1], samples[6]);
                break;
            }
        } else if !gpu.submit()? {
            break;
        }
    }
    gpu.release()
}

#[cfg(test)]
pub(super) fn check_weights(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let rig = Skeleton::new(
        ["A", "B"]
            .map(|name| Bone {
                name: name.into(),
                parent: None,
                bind_local: Transform::IDENTITY,
            })
            .into(),
    )?;
    let clip = AnimationClip::new(
        &rig,
        2.,
        [0, 1]
            .map(|bone| BoneTrack {
                bone,
                interpolation: Interpolation::Linear,
                keys: [0., if bone == 0 { 3. } else { -1. }, 2.]
                    .into_iter()
                    .enumerate()
                    .map(|(i, x)| Keyframe {
                        time: i as f32,
                        local: Transform::from_position(Vector3::new(x, 0., 0.)),
                    })
                    .collect(),
            })
            .into(),
    )?;
    let mesh = box_mesh([0.35; 3])?;
    let weights = vec![
        VertexWeights {
            joints: [0, 1, 0, 0],
            weights: [1., 3., 0., 0.]
        };
        mesh.vertex_count()
    ];
    let mesh = mesh.with_skin(&rig, weights)?;
    let mut pose = SkeletonPose::new(&rig);
    let mut scene = ComponentScene::new();
    let id = scene.create_entity("Weighted cube");
    scene.entity_mut(id).unwrap().set_model(ModelComponent::new(
        0,
        Material {
            albedo: [1.; 3],
            roughness: 0.5,
            metallic: 0.,
            emission: 1.,
        },
    ));
    let mut renderer = SceneRenderer::deferred_taa(gpu, &[&mesh], 1, DrawMode::GpuDriven, None)?;
    for time in [0., 1., 2., 1.] {
        clip.sample(time, PlaybackMode::Once, &mut pose)?;
        renderer.set_skin_pose(0, &pose)?;
        renderer.update_components(gpu, &mut scene)?;
        let pixel = gpu.submit_sample()?.unwrap();
        println!("Weighted skin {time} {pixel:?}");
        assert_eq!(pixel[0] > 100, time != 2.);
    }
    gpu.release()
}
