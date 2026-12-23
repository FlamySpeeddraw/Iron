use super::*;
use crate::{Camera, Vertex};

fn triangle(z: f32) -> [Vector3; 3] {
    [
        Vector3::new(-1., -1., z),
        Vector3::new(1., -1., z),
        Vector3::new(0., 1., z),
    ]
}

fn wall(z: f32) -> Hierarchy {
    let mut depth = Hierarchy::new();
    depth.reset(Matrix4::IDENTITY, [1280, 720]);
    depth.rasterize(triangle(z));
    depth.build();
    depth
}

#[test]
fn rejects_only_fully_covered_bounds_behind_surface() {
    let depth = wall(0.);
    assert!(depth.hidden(Vector3::new(0., 0., 0.6), 0.17));
    assert!(!depth.hidden(Vector3::new(0., 0., 0.1), 0.12));
    assert!(!depth.hidden(Vector3::new(0., 0., -0.4), 0.02));
    assert!(!depth.hidden(Vector3::new(0.48, 0., 0.6), 0.11));
    assert!(!depth.hidden(Vector3::new(0., 0., 0.9), 0.2));
    assert!(!depth.hidden(Vector3::new(0., 0., 0.), 0.));
}

#[test]
fn pyramid_keeps_holes_and_drops_previous_frame() {
    let mut depth = Hierarchy::new();
    depth.reset(Matrix4::IDENTITY, [800, 400]);
    let center = Vector3::new(0., 0., 0.7);
    for sign in [-1., 1.] {
        let side = triangle(0.).map(|v| Vector3::new(sign * (0.5 + v.x * 0.49), v.y, 0.));
        depth.rasterize(side);
    }
    depth.build();
    assert!(depth.hidden(Vector3::new(-0.5, 0., 0.5), 0.02));
    assert!(depth.hidden(Vector3::new(0.5, 0., 0.5), 0.02));
    assert!(!depth.hidden(center, 0.14));
    depth.rasterize(triangle(0.));
    depth.build();
    assert!(depth.hidden(center, 0.14));
    depth.reset(Matrix4::IDENTITY, [1920, 1080]);
    depth.build();
    assert!(!depth.hidden(center, 0.14));
}

#[test]
fn perspective_clipping_and_degenerate_occluders_are_conservative() {
    let camera = Camera::perspective(std::f32::consts::FRAC_PI_2, 1., 0.1, 100.).unwrap();
    let mut depth = Hierarchy::new();
    depth.reset(camera.view_projection_matrix(), [512, 512]);
    let center = Vector3::new(0., 0., -4.);
    depth.rasterize(triangle(1.));
    depth.rasterize(triangle(-0.05));
    depth.rasterize([Vector3::new(0., 0., -1.); 3]);
    depth.build();
    assert!(!depth.hidden(center, 0.1));
    depth.rasterize(triangle(-1.));
    depth.build();
    assert!(depth.hidden(center, 0.1));
    assert!(!depth.hidden(Vector3::new(0., 0., -0.2), 0.15));
    assert!(!depth.hidden(Vector3::new(0., 0., 1.), 0.1));
}

#[test]
fn compacts_frustum_indices_and_preserves_gpu_metadata() {
    let mesh = Mesh::new(
        triangle(0.)
            .map(|v| Vertex {
                position: v.to_array(),
                normal: [0., 0., 1.],
            })
            .to_vec(),
    )
    .unwrap()
    .with_occluder(true);
    let mut filter = Occlusion::new(&[&mesh], &[[0.; 4]]).unwrap();
    let start = super::super::renderer::HEADER;
    let mut words = vec![[0; 4]; start + 24 * 4];
    for i in [12, 17, 22] {
        words[start + i] = 1f32.to_ne_bytes();
    }
    for (i, z) in [(1, 0.6f32), (2, -0.6), (3, -0.3)] {
        let base = start + i * 24;
        words[base + 2] = z.to_ne_bytes();
        words[base + 3] = 0.1f32.to_ne_bytes();
        words[base + 8] = 3u32.to_ne_bytes();
    }
    let mut gpu = words.clone();
    for index in [0u32, 1, 3] {
        words.extend([index.to_ne_bytes(), [0; 4], [0; 4], [0; 4]]);
    }
    assert_eq!(
        filter.filter(Matrix4::IDENTITY, [512, 512], &mut words, 4, false, None),
        1
    );
    assert_eq!(words.len(), start + 96 + 8);
    assert_eq!(words[start + 96], 0u32.to_ne_bytes());
    assert_eq!(words[start + 100], 3u32.to_ne_bytes());
    assert_eq!(
        filter.filter(Matrix4::IDENTITY, [512, 512], &mut gpu, 4, true, None),
        1
    );
    assert_eq!(gpu[start + 24 + 15], 1f32.to_ne_bytes());
    assert_eq!(gpu[start + 24 + 8], 3u32.to_ne_bytes());
    gpu[start] = 4f32.to_ne_bytes();
    assert_eq!(
        filter.filter(Matrix4::IDENTITY, [512, 512], &mut gpu, 4, true, None),
        0
    );
    assert_eq!(gpu[start + 24 + 15], 0f32.to_ne_bytes());
}
