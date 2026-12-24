use super::*;
use crate::Vector4;

#[test]
fn boxes_and_orthographic_frustums_have_the_same_edges() {
    let mut draw = DebugDraw::default();
    let bounds = Aabb::new(Vector3::splat(-1.), Vector3::splat(1.)).unwrap();
    draw.aabb(bounds, Vector3::Y);
    assert_eq!(draw.lines().len(), 12);
    for corner in bounds.corners() {
        assert_eq!(
            draw.lines()
                .iter()
                .filter(|e| e.start == corner || e.end == corner)
                .count(),
            3
        )
    }
    let edges = draw.lines().to_vec();
    draw.clear();
    let frustum = Frustum::from_view_projection(Matrix4::IDENTITY).unwrap();
    draw.frustum(&frustum, Vector3::Y).unwrap();
    assert_eq!(draw.lines(), edges);
}

#[test]
fn perspective_corners_project_to_clip_edges() {
    let matrix = Matrix4::perspective(1.2, 1.8, 0.2, 70.).unwrap()
        * Matrix4::from_translation(Vector3::new(1., -2., 3.));
    let mut draw = DebugDraw::default();
    draw.frustum(&Frustum::from_view_projection(matrix).unwrap(), Vector3::X)
        .unwrap();
    assert_eq!(draw.lines().len(), 12);
    for line in draw.lines() {
        for point in [line.start, line.end] {
            let clip = matrix * Vector4::from_vector3(point, 1.);
            assert!(clip.w > 0.);
            for n in [clip.x, clip.y, clip.z] {
                assert!((n.abs() / clip.w - 1.).abs() < 0.0001)
            }
        }
    }
}

#[test]
fn spheres_are_closed_and_axes_follow_the_transform() {
    let mut draw = DebugDraw::default();
    let center = Vector3::new(7., 2., -3.);
    draw.sphere(BoundingSphere::new(center, 2.).unwrap(), Vector3::Z);
    assert_eq!(draw.lines().len(), 96);
    for (i, line) in draw.lines().iter().enumerate() {
        assert!(((line.start - center).length() - 2.).abs() < 0.00001);
        assert_eq!(line.end, draw.lines()[(i + 3) % 96].start);
    }
    draw.clear();
    draw.axes(Matrix4::from_translation(center), 3.);
    assert_eq!(draw.lines().len(), 3);
    for (line, axis) in draw
        .lines()
        .iter()
        .zip([Vector3::X, Vector3::Y, Vector3::Z])
    {
        assert_eq!(line.start, center);
        assert_eq!(line.end, center + axis * 3.);
        assert_eq!(line.color, axis);
    }
}
