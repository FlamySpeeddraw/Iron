use super::*;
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
        (1, 0, 0., 0., gold),
        (2, 0, 0., 0., gold),
        (0, 1, 0., 1., blue),
        (1, 1, 0., 1., blue),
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
    let mut renderer = SceneRenderer::from_meshes(
        gpu,
        &[
            &box_mesh([0.32, 0.32, 0.37])?,
            &box_mesh([0.18, 0.85, 0.2])?,
            &box_mesh([0.46, 0.12, 0.23])?,
            &box_mesh([0.08, 0.3, 0.16])?,
        ],
        9,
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
    println!("F8 | Espace pause | 1/2 vitesse | souris orbite | molette zoom | R reset");
    while verify || running(gpu) {
        let time = if verify {
            [0., 1., clip.duration()][samples.len()]
        } else {
            let now = Instant::now();
            controls.update(gpu.input(), (now - previous).as_secs_f32().min(0.1));
            previous = now;
            if gpu.input().is_key_pressed(Key::R) {
                controls = initial();
            }
            controls.phase * clip.duration() / std::f32::consts::TAU
        };
        controls.camera(&mut scene.scene);
        clip.sample(time, PlaybackMode::Loop, &mut pose)?;
        scene.apply_pose(&arm, &pose)?;
        renderer.update_components(gpu, &mut scene)?;
        if verify {
            samples.push(
                gpu.submit_sample()?
                    .ok_or_else(|| BackendError("Missing skeleton sample".into()))?,
            );
            if samples.len() == 3 {
                println!("F8 skeleton pixels {samples:?}");
                assert_ne!(samples[0], samples[1]);
                assert_eq!(samples[0], samples[2]);
                break;
            }
        } else if !gpu.submit()? {
            break;
        }
    }
    gpu.release()
}
