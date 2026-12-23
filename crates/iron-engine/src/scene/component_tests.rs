use super::*;
use crate::{Camera, Quaternion, Transform, Vector3};

#[test]
fn parenting_is_atomic_and_scene_local() {
    let mut scene = ComponentScene::new();
    let a = scene.create_entity("a");
    let b = scene.create_entity("b");
    let c = scene.create_entity("c");
    let foreign = ComponentScene::new().create_entity("a");
    scene.set_parent(b, Some(a)).unwrap();
    scene.set_parent(c, Some(b)).unwrap();
    assert!(scene.set_parent(a, Some(c)).is_err());
    assert!(scene.set_parent(b, Some(foreign)).is_err());
    assert_eq!(scene.entity(a).unwrap().children(), &[b]);
    scene.set_parent(c, Some(a)).unwrap();
    assert!(scene.entity(b).unwrap().children().is_empty());
    scene
        .entity_mut(c)
        .unwrap()
        .set_camera(CameraComponent::default());
    scene.set_active_camera(c).unwrap();
    scene.destroy_entity(a).unwrap();
    assert_eq!(scene.active_camera(), None);
    assert_eq!(scene.entities().count(), 0);
    assert_ne!(a, scene.create_entity("a"));
    assert!(scene.destroy_entity(a).is_err());
}

#[test]
fn hierarchy_drives_camera_and_light() {
    let mut scene = ComponentScene::new();
    let child = scene.create_entity("camera");
    let root = scene.create_entity("parent");
    scene.set_parent(child, Some(root)).unwrap();
    scene
        .set_transform(
            root,
            Transform::new(
                Vector3::new(1., 2., 3.),
                Quaternion::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vector3::new(2., 1., 1.),
            ),
        )
        .unwrap();
    scene
        .set_transform(child, Transform::from_position(Vector3::new(1., 0., 0.)))
        .unwrap();
    let mut camera = Camera::default();
    camera.set_position(Vector3::ZERO);
    let entity = scene.entity_mut(child).unwrap();
    entity.set_camera(CameraComponent::new(camera));
    entity.set_light(LightComponent::directional(Vector3::new(1., 0., 0.), 2.));
    scene.set_active_camera(child).unwrap();
    scene.update_world_transforms().unwrap();
    assert!((scene.view.as_ref().unwrap().position() - Vector3::new(1., 4., 3.)).length() < 1e-5);
    let LightComponent::Directional(light) = scene.lights[0] else {
        panic!()
    };
    assert!((light.direction - Vector3::new(0., 1., 0.)).length() < 1e-5);
    scene.entity_mut(root).unwrap().set_enabled(false);
    scene.update_world_transforms().unwrap();
    assert!(scene.view.is_none() && scene.lights.is_empty());
}

#[test]
fn multiple_lights_and_invalid_transforms() {
    let mut scene = ComponentScene::new();
    let a = scene.create_entity("a");
    let b = scene.create_entity("b");
    for id in [a, b] {
        scene
            .entity_mut(id)
            .unwrap()
            .set_light(LightComponent::directional(Vector3::ONE, 1.));
    }
    scene.update_world_transforms().unwrap();
    assert_eq!(scene.lights.len(), 2);
    scene.entity_mut(a).unwrap().remove_light();
    scene.update_world_transforms().unwrap();
    scene
        .set_transform(b, Transform::from_position(Vector3::new(f32::NAN, 0., 0.)))
        .unwrap();
    assert!(scene.update_world_transforms().is_err());
}

#[test]
fn local_lights_inherit_position_and_rotation() {
    let mut scene = ComponentScene::new();
    let parent = scene.create_entity("parent");
    let point = scene.create_entity("point");
    let spot = scene.create_entity("spot");
    let x = Vector3::new(1., 0., 0.);
    let y = Vector3::new(0., 1., 0.);
    scene
        .set_transform(
            parent,
            Transform::new(
                x,
                Quaternion::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vector3::ONE * 2.,
            ),
        )
        .unwrap();
    scene.set_parent(point, Some(parent)).unwrap();
    scene.set_parent(spot, Some(parent)).unwrap();
    scene
        .entity_mut(point)
        .unwrap()
        .set_light(LightComponent::point(crate::PointLight {
            position: x,
            ..Default::default()
        }));
    scene
        .entity_mut(spot)
        .unwrap()
        .set_light(LightComponent::spot(crate::SpotLight {
            position: x,
            direction: x,
            ..Default::default()
        }));
    scene.update_world_transforms().unwrap();
    assert!(lighting::primary(&scene.lights).is_none());
    let LightComponent::Point(p) = scene.lights[0] else {
        panic!()
    };
    let LightComponent::Spot(s) = scene.lights[1] else {
        panic!()
    };
    assert!((p.position - x - y * 2.).length() < 1e-5);
    assert_eq!(p.position, s.position);
    assert!((s.direction - y).length() < 1e-5);
    let id = scene.create_entity("sun");
    scene
        .entity_mut(id)
        .unwrap()
        .set_light(LightComponent::directional(y, 1.));
    scene.update_world_transforms().unwrap();
    assert_eq!(lighting::primary(&scene.lights), Some((2, y)));
}

#[test]
fn light_capacity_counts_only_enabled_entities() {
    let mut scene = ComponentScene::new();
    for _ in 0..lighting::MAX_LIGHTS {
        let id = scene.create_entity("light");
        scene
            .entity_mut(id)
            .unwrap()
            .set_light(LightComponent::point(crate::PointLight::default()));
    }
    scene.update_world_transforms().unwrap();
    let id = scene.create_entity("extra");
    scene
        .entity_mut(id)
        .unwrap()
        .set_light(LightComponent::directional(Vector3::ONE, 1.));
    assert!(scene.update_world_transforms().is_err());
    scene.entity_mut(id).unwrap().set_enabled(false);
    scene.update_world_transforms().unwrap();
    assert_eq!(scene.lights.len(), lighting::MAX_LIGHTS);
}

#[test]
fn invalid_local_lights_are_rejected() {
    let mut scene = ComponentScene::new();
    let id = scene.create_entity("invalid");
    for light in [
        LightComponent::point(crate::PointLight {
            attenuation: crate::LightAttenuation::new(0., 1., 1.),
            ..Default::default()
        }),
        LightComponent::spot(crate::SpotLight {
            outer_angle: 0.,
            ..Default::default()
        }),
        LightComponent::directional(Vector3::ZERO, 1.),
    ] {
        scene.entity_mut(id).unwrap().set_light(light);
        assert!(scene.update_world_transforms().is_err());
    }
}

#[test]
fn particle_emitters_follow_enabled_parents_and_validate_parameters() {
    let mut scene = ComponentScene::new();
    let parent = scene.create_entity("Root");
    let child = scene.create_entity("Jet");
    scene.set_parent(child, Some(parent)).unwrap();
    scene
        .set_transform(
            parent,
            Transform::new(
                Vector3::Y,
                Quaternion::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vector3::ONE,
            ),
        )
        .unwrap();
    let emitter = ParticleEmitter {
        rate: 10.,
        lifetime: 2.,
        velocity: Vector3::X,
        spread: 0.,
        acceleration: -Vector3::Y,
        radius: 0.1,
        color: [1.; 4],
    };
    scene
        .entity_mut(child)
        .unwrap()
        .set_particle_emitter(emitter);
    scene.update_transforms(None).unwrap();
    let packed = scene.emitters[0];
    assert_eq!(packed[0], [0., 1., 0., 10.]);
    assert!((packed[1][1] - 1.).abs() < 1e-5);
    scene.entity_mut(parent).unwrap().set_enabled(false);
    scene.update_transforms(None).unwrap();
    assert!(scene.emitters.is_empty());
    scene.entity_mut(parent).unwrap().set_enabled(true);
    for invalid in [
        ParticleEmitter {
            lifetime: 0.,
            ..emitter
        },
        ParticleEmitter {
            rate: f32::NAN,
            ..emitter
        },
        ParticleEmitter {
            color: [2.; 4],
            ..emitter
        },
    ] {
        scene
            .entity_mut(child)
            .unwrap()
            .set_particle_emitter(invalid);
        assert!(scene.update_transforms(None).is_err());
    }
    scene.entity_mut(child).unwrap().remove_particle_emitter();
    for _ in 0..=MAX_PARTICLE_EMITTERS {
        let id = scene.create_entity("Jet");
        scene.entity_mut(id).unwrap().set_particle_emitter(emitter);
    }
    assert!(scene.update_transforms(None).is_err());
}

#[test]
fn skeleton_inherits_external_parent_and_rejects_reparenting() {
    use crate::{Bone, Skeleton, SkeletonPose};
    let mut scene = ComponentScene::new();
    let base = scene.create_entity("base");
    let offset = Transform::from_position(Vector3::ONE);
    scene.set_transform(base, offset).unwrap();
    let s = Skeleton::new(vec![
        Bone {
            name: "root".into(),
            parent: None,
            bind_local: offset,
        },
        Bone {
            name: "tip".into(),
            parent: Some(0),
            bind_local: offset,
        },
    ])
    .unwrap();
    let instance = scene.instantiate_skeleton(&s, Some(base)).unwrap();
    let pose = SkeletonPose::new(&s);
    scene.apply_pose(&instance, &pose).unwrap();
    scene.update_world_transforms().unwrap();
    let root = instance.entities()[0];
    let tip = instance.entities()[1];
    assert_eq!(
        scene.entity(tip).unwrap().transform().world_matrix(),
        offset.to_matrix() * pose.global_matrices()[1]
    );
    scene.set_transform(root, Transform::IDENTITY).unwrap();
    scene.set_parent(tip, None).unwrap();
    assert!(scene.apply_pose(&instance, &pose).is_err());
    assert_eq!(
        scene.entity(root).unwrap().transform().local(),
        Transform::IDENTITY
    );
}
