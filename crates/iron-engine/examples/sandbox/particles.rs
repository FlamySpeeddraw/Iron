use super::*;
use engine::{ComponentScene, ParticleEmitter, Transform};

#[cfg(test)]
fn emitter(color: [f32; 4]) -> ParticleEmitter {
    ParticleEmitter {
        rate: 1.,
        lifetime: 2.,
        velocity: Vector3::ZERO,
        spread: 0.,
        acceleration: Vector3::ZERO,
        radius: 0.5,
        color,
    }
}

pub(super) fn run(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let mesh = cube()?;
    let mut scene = ComponentScene::new();
    scene.scene.shadows = false;
    scene.scene.bloom = 0.35;
    let parent = scene.create_entity("Fountain");
    for (i, color) in [[0.08, 1.4, 3., 0.8], [3., 0.6, 0.08, 0.8]]
        .into_iter()
        .enumerate()
    {
        let id = scene.create_entity("Jet");
        scene.set_parent(id, Some(parent))?;
        let side = 2. * i as f32 - 1.;
        scene.set_transform(
            id,
            Transform::from_position(Vector3::new(side * 0.8, -1.7, 0.)),
        )?;
        scene
            .entity_mut(id)
            .unwrap()
            .set_particle_emitter(ParticleEmitter {
                rate: 210.,
                lifetime: 2.,
                velocity: Vector3::new(-side * 1.6, 7., 0.),
                spread: 1.2,
                acceleration: Vector3::new(0., -8., 0.),
                radius: 0.085,
                color,
            });
    }
    scene.scene.instances.push(Instance {
        mesh: 0,
        position: [0., -6.8, 0.],
        scale: 5.,
        yaw: 0.,
        material: Material {
            albedo: [0.1, 0.13, 0.18],
            metallic: 0.2,
            roughness: 0.5,
            emission: 0.,
        },
    });
    let mut renderer = SceneRenderer::with_particles(gpu, &[&mesh], 1, None)?;
    let mut camera = Controls {
        radius: 10.,
        elevation: 0.18,
        ..Default::default()
    };
    let mut last = Instant::now();
    println!("F7 | Espace : pause | E : emission | Fleches / souris : orbite");
    while running(gpu) {
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        camera.update(gpu.input(), dt);
        if gpu.input().is_key_pressed(Key::E) {
            let root = scene.entity_mut(parent).unwrap();
            root.set_enabled(!root.is_enabled());
        }
        camera.camera(&mut scene.scene);
        renderer.update_particles(gpu, &mut scene, if camera.paused { 0. } else { dt })?;
        gpu.submit()?;
    }
    gpu.release()
}

#[cfg(test)]
pub(super) fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let mesh = cube()?;
    let mut scene = ComponentScene::new();
    scene.scene.shadows = false;
    scene.scene.bloom = 0.;
    let root = scene.create_entity("Root");
    let mut ids = Vec::new();
    for (z, color) in [(1., [1., 0., 0., 0.65]), (-1., [0., 0., 1., 0.65])] {
        let id = scene.create_entity("Emitter");
        ids.push(id);
        scene.set_parent(id, Some(root))?;
        scene.set_transform(id, Transform::from_position(Vector3::new(0., 0., z)))?;
        let mut source = emitter(color);
        if z > 0. {
            source.lifetime = 1.;
        }
        scene.entity_mut(id).unwrap().set_particle_emitter(source);
    }
    let mut renderer = SceneRenderer::with_particles(gpu, &[&mesh], 1, None)?;
    let offset = renderer.particle_draw_offset().unwrap();
    let mut data = vec![0; gpu.statistics().buffer_bytes];
    let mut sample = |scene: &mut ComponentScene, dt, expected: u32| -> EngineResult<[u8; 4]> {
        renderer.update_particles(gpu, scene, dt)?;
        let pixel = gpu.submit_sample()?.unwrap();
        gpu.wait_for_submission()?;
        gpu.read_storage(&mut data)?;
        let count = u32::from_ne_bytes(data[offset + 4..offset + 8].try_into().unwrap());
        println!("Particles {count}, pixel {pixel:?}");
        assert_eq!(count, expected);
        Ok(pixel)
    };
    let empty = sample(&mut scene, 0.5, 0)?;
    let front = sample(&mut scene, 0.5, 2)?;
    assert!(front[0] > front[2] && front[2] > empty[2]);
    scene.entity_mut(root).unwrap().set_enabled(false);
    scene.scene.camera.set_position(Vector3::new(0., 0., -5.));
    scene.scene.camera.look_at(Vector3::ZERO, Vector3::Y);
    let back = sample(&mut scene, 0., 2)?;
    assert!(back[2] > back[0] && back[0] > empty[0]);
    scene.scene.instances.push(Instance {
        mesh: 0,
        position: [0., 0., -2.],
        scale: 0.3,
        yaw: 0.,
        material: Material {
            albedo: [0., 1., 0.],
            metallic: 0.,
            roughness: 1.,
            emission: 2.,
        },
    });
    let opaque = sample(&mut scene, 0., 2)?;
    assert!(opaque[1] > 200);
    let blocker = scene.scene.instances.pop().unwrap();
    let remaining = sample(&mut scene, 1., 1)?;
    assert!(remaining[2] > 150 && remaining[0] == 0);
    assert_eq!(sample(&mut scene, 1., 0)?, empty);
    scene.scene.instances.push(blocker);
    assert_eq!(sample(&mut scene, 0., 0)?, opaque);
    scene.scene.instances.clear();
    scene.entity_mut(ids[1]).unwrap().remove_particle_emitter();
    scene.entity_mut(root).unwrap().set_enabled(true);
    let mut moving = emitter([1., 0., 0., 1.]);
    moving.acceleration = Vector3::X * 8.;
    scene
        .entity_mut(ids[0])
        .unwrap()
        .set_particle_emitter(moving);
    assert!(sample(&mut scene, 1., 1)?[0] > 200);
    scene.entity_mut(root).unwrap().set_enabled(false);
    assert_eq!(sample(&mut scene, 0.5, 1)?, empty);
    assert_eq!(sample(&mut scene, 1.5, 0)?, empty);
    scene.entity_mut(root).unwrap().set_enabled(true);
    scene.set_transform(root, Transform::from_position(Vector3::new(3., 0., 0.)))?;
    let mut many = emitter([1.; 4]);
    many.rate = 1024.;
    scene.entity_mut(ids[0]).unwrap().set_particle_emitter(many);
    assert_eq!(sample(&mut scene, 1., 1024)?, empty);
    gpu.release()
}
