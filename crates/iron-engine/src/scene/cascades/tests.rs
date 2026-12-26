use super::*;

#[test]
fn uniform_logarithmic_and_orthographic_splits() {
    let mut config = CascadeConfig {
        max_distance: 81.,
        split_lambda: 1.,
        ..Default::default()
    };
    let camera = Camera::perspective(1., 1., 1., 200.).unwrap();
    let levels = shadow_cascades(&camera, Vector3::Y, config).unwrap();
    for (level, expected) in levels.iter().zip([3., 9., 27., 81.]) {
        assert!((level.far - expected).abs() < 0.0001);
    }
    config.split_lambda = 0.;
    let levels = shadow_cascades(&camera, Vector3::Y, config).unwrap();
    assert_eq!(levels.map(|c| c.far), [21., 41., 61., 81.]);
    config.split_lambda = 1.;
    let ortho = Camera::orthographic(7., 2., -2., 38.).unwrap();
    let levels = shadow_cascades(&ortho, Vector3::NEG_Y, config).unwrap();
    assert_eq!(levels.map(|c| c.far), [8., 18., 28., 38.]);
}

#[test]
fn all_corners_including_overlap_are_covered() {
    for mut camera in [
        Camera::perspective(1.2, 2., 0.15, 500.).unwrap(),
        Camera::orthographic(12., 0.6, 0.1, 70.).unwrap(),
    ] {
        camera.set_position(Vector3::new(4., 2., 11.));
        assert!(camera.look_at(Vector3::ZERO, Vector3::Y));
        let config = CascadeConfig::default();
        let levels = shadow_cascades(&camera, Vector3::new(-1., 1., 0.3), config).unwrap();
        for (i, cascade) in levels.iter().enumerate() {
            if i > 0 {
                assert_eq!(cascade.near, levels[i - 1].blend_start);
                assert!(cascade.near < levels[i - 1].far);
            }
            for depth in [cascade.near, cascade.far] {
                let half = match camera.projection() {
                    Projection::Perspective { fov_y, .. } => depth * (fov_y * 0.5).tan(),
                    Projection::Orthographic { height, .. } => height * 0.5,
                };
                for x in [-1., 1.] {
                    for y in [-1., 1.] {
                        let corner = camera.position()
                            + camera.forward() * depth
                            + camera.right() * (half * x * camera.aspect_ratio())
                            + camera.up() * (half * y);
                        let uvz = cascade.matrix * Vector4::from_vector3(corner, 1.);
                        for value in [uvz.x, uvz.y, uvz.z] {
                            assert!((0.0..=1.0).contains(&value));
                        }
                    }
                }
            }
        }
        let mut words = Vec::new();
        write(&mut words, &levels, &camera, config);
        assert_eq!(words.len(), PARAM_WORDS);
    }
}

#[test]
fn resolution_controls_texel_size_and_gpu_parameters() {
    let camera = Camera::default();
    let mut config = CascadeConfig::default();
    let fine = shadow_cascades(&camera, Vector3::Z, config).unwrap();
    config.resolution = 256;
    let coarse = shadow_cascades(&camera, Vector3::Z, config).unwrap();
    assert!(coarse[0].texel_size > fine[0].texel_size);
    let mut words = Vec::new();
    write(&mut words, &coarse, &camera, config);
    assert_eq!(f32::from_ne_bytes(words[PARAM_WORDS - 2]), 256.);
    for resolution in [0, 63, SHADOW_RESOLUTION + 1] {
        config.resolution = resolution;
        assert!(!config.is_valid());
    }
}

#[test]
fn lateral_motion_snaps_to_texels() {
    let mut camera = Camera::default();
    let config = CascadeConfig::default();
    let sample = |camera: &Camera| shadow_cascades(camera, Vector3::Z, config).unwrap()[0];
    let first = sample(&camera);
    camera.set_position(Vector3::X * (first.texel_size * 0.4));
    assert_eq!(first.matrix, sample(&camera).matrix);
    camera.set_position(Vector3::X * (first.texel_size * 0.7));
    let delta = first.matrix.w_axis.x - sample(&camera).matrix.w_axis.x;
    assert!((delta - 1. / SHADOW_RESOLUTION as f32).abs() < 1e-6);
}

#[test]
fn invalid_inputs_and_zero_overlap() {
    let camera = Camera::default();
    let config = CascadeConfig {
        transition: 0.,
        ..Default::default()
    };
    let levels = shadow_cascades(&camera, Vector3::Y, config).unwrap();
    assert!(levels.iter().all(|c| c.far == c.blend_start));
    assert!(shadow_cascades(&camera, Vector3::ZERO, config).is_err());
    for bad in [
        CascadeConfig {
            split_lambda: 1.1,
            ..config
        },
        CascadeConfig {
            depth_bias: f32::NAN,
            ..config
        },
        CascadeConfig {
            caster_padding: -1.,
            ..config
        },
        CascadeConfig {
            filter_radius: 3,
            ..config
        },
        CascadeConfig {
            max_distance: camera.projection().near(),
            ..config
        },
    ] {
        assert!(shadow_cascades(&camera, Vector3::Y, bad).is_err());
    }
}

#[test]
fn graph_orders_storage_update_before_hdr_draw() {
    use crate::backend::{ComputeStage, FramePlan, FrameProgram, ScenePasses};
    let program = FrameProgram {
        compute: "@compute @workgroup_size(1) fn main() {}",
        vertex: "",
        fragment: "",
        image_size: [1, 1],
        buffer_bytes: 16,
        workgroups: [1; 3],
    };
    let stages = [ComputeStage {
        name: "CascadedShadows",
        shader: program.compute,
        workgroups: [1; 3],
    }];
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::Forward(None))
        .unwrap();
    let storage = graph.find_resource("Storage").unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.scene_index(), 2);
    assert_eq!(plan.pass_name(1), Some("CascadedShadows"));
    let pass = plan.descriptor(1).unwrap();
    assert_eq!(pass.access_count(), 1);
    assert!(pass.reads_resource(storage) && pass.writes_resource(storage));
    assert!(plan.descriptor(2).unwrap().reads_resource(storage));

    let graph = program
        .build_graph(&stages, true, false, ScenePasses::Deferred)
        .unwrap();
    let buffer = graph.find_resource("GBuffer").unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.pass_name(2), Some("Geometry"));
    assert_eq!(plan.pass_name(3), Some("Lighting"));
    assert_eq!(plan.pass_name(4), Some("Composite"));
    assert!(plan.descriptor(2).unwrap().writes_resource(buffer));
    assert!(plan.descriptor(3).unwrap().reads_resource(buffer));
    assert_eq!(plan.intermediate_inputs(), &[[0, 0], [1, 1]]);
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::Ssao)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.pass_name(3), Some("SSAO"));
    assert_eq!(plan.pass_name(4), Some("Lighting"));
    assert_eq!(plan.intermediate_inputs(), &[[0, 0], [0, 1], [2, 2]]);
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::Ssr)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.pass_name(5), Some("SSR"));
    assert_eq!(
        plan.intermediate_inputs(),
        &[[0, 0], [0, 1], [0, 2], [3, 3]]
    );

    let graph = program
        .build_graph(&stages, true, false, ScenePasses::Taa)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.pass_name(6), Some("Velocity"));
    assert_eq!(plan.pass_name(7), Some("TAA"));
    assert_eq!(plan.history_target(), Some(5));
    assert!(plan.targets()[5].transfer_source);
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::MotionBlur)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.history_target(), Some(5));
    assert_eq!(plan.pass_name(8), Some("MotionBlur"));
    assert_eq!(&plan.intermediate_inputs()[4..], &[[4, 3], [4, 5], [6, 6]]);
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::DepthOfField)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.history_target(), Some(5));
    assert_eq!(plan.pass_name(9), Some("CircleOfConfusion"));
    assert_eq!(plan.pass_name(10), Some("DepthOfField"));
    assert_eq!(&plan.intermediate_inputs()[6..], &[[0, 6], [7, 7], [8, 8]]);
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::VolumetricLighting)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.history_target(), Some(6));
    assert_eq!(plan.pass_name(6), Some("VolumetricLighting"));
    assert_eq!(plan.pass_name(8), Some("TAA"));
    assert_eq!(&plan.intermediate_inputs()[3..6], &[[0, 3], [0, 0], [5, 4]]);
    let graph = program
        .build_graph(&stages, true, false, ScenePasses::GlobalIllumination)
        .unwrap();
    let plan = FramePlan::from_graph(&program, graph).unwrap();
    assert_eq!(plan.history_target(), Some(8));
    assert_eq!(plan.pass_name(5), Some("DiffuseGI"));
    assert_eq!(plan.pass_name(6), Some("FilterGI"));
    assert_eq!(plan.pass_name(7), Some("SSR"));
    assert_eq!(plan.pass_name(10), Some("TAA"));
    assert_eq!(
        &plan.intermediate_inputs()[2..6],
        &[[0, 2], [3, 2], [0, 4], [0, 5]]
    );
}
