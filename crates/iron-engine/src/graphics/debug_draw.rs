use crate::{Aabb, BoundingSphere, EngineError, EngineResult, Frustum, Matrix4, Plane, Vector3};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebugLine {
    pub start: Vector3,
    pub end: Vector3,
    pub color: Vector3,
}

#[derive(Default)]
pub struct DebugDraw {
    lines: Vec<DebugLine>,
}

fn intersection(a: Plane, b: Plane, c: Plane) -> EngineResult<Vector3> {
    let (x, y, z) = (a.normal(), b.normal(), c.normal());
    let yz = y.cross(z);
    let det = x.dot(yz);
    if !det.is_normal() {
        return Err(EngineError("Degenerate frustum".into()));
    }
    let point =
        (yz * (-a.distance()) + z.cross(x) * (-b.distance()) + x.cross(y) * (-c.distance())) / det;
    if !point.is_finite() {
        return Err(EngineError("Invalid frustum corner".into()));
    }
    Ok(point)
}

impl DebugDraw {
    pub fn lines(&self) -> &[DebugLine] {
        &self.lines
    }
    pub fn clear(&mut self) {
        self.lines.clear()
    }
    pub fn line(&mut self, start: Vector3, end: Vector3, color: Vector3) {
        self.lines.push(DebugLine { start, end, color });
    }
    fn edges(&mut self, corners: [Vector3; 8], color: Vector3) {
        self.lines.reserve(12);
        for (i, &corner) in corners.iter().enumerate() {
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    self.line(corner, corners[i | bit], color)
                }
            }
        }
    }
    pub fn aabb(&mut self, bounds: Aabb, color: Vector3) {
        self.edges(bounds.corners(), color)
    }
    pub fn axes(&mut self, transform: Matrix4, length: f32) {
        let origin = transform.transform_point_3d(Vector3::ZERO);
        for axis in [Vector3::X, Vector3::Y, Vector3::Z] {
            self.line(origin, transform.transform_point_3d(axis * length), axis);
        }
    }
    pub fn sphere(&mut self, bounds: BoundingSphere, color: Vector3) {
        const SEGMENTS: usize = 32;
        let center = bounds.center();
        let r = bounds.radius();
        let rings = |x, y| {
            [
                Vector3::new(x, y, 0.),
                Vector3::new(x, 0., y),
                Vector3::new(0., x, y),
            ]
            .map(|p| center + p * r)
        };
        let first = rings(1., 0.);
        let mut previous = first;
        self.lines.reserve(3 * SEGMENTS);
        for i in 1..=SEGMENTS {
            let next = if i == SEGMENTS {
                first
            } else {
                let (s, c) = (std::f32::consts::TAU * i as f32 / SEGMENTS as f32).sin_cos();
                rings(c, s)
            };
            for j in 0..3 {
                self.line(previous[j], next[j], color)
            }
            previous = next;
        }
    }
    pub fn frustum(&mut self, frustum: &Frustum, color: Vector3) -> EngineResult<()> {
        let planes = frustum.planes();
        let mut corners = [Vector3::ZERO; 8];
        for (i, corner) in corners.iter_mut().enumerate() {
            *corner = intersection(
                planes[i & 1],
                planes[2 + ((i >> 1) & 1)],
                planes[4 + (i >> 2)],
            )?;
        }
        self.edges(corners, color);
        Ok(())
    }
}
