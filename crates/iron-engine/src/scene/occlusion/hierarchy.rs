use crate::{Matrix4, Vector2, Vector3, Vector4};

const SIZE: usize = 128;
const BIAS: f32 = 0.00002;

pub(super) struct Hierarchy {
    levels: Vec<Vec<f32>>,
    matrix: Matrix4,
    guard: f32,
    pub covered: bool,
}

impl Hierarchy {
    pub fn new() -> Self {
        let levels = (0..=SIZE.ilog2())
            .map(|i| vec![1.; (SIZE >> i).pow(2)])
            .collect();
        Self {
            levels,
            matrix: Matrix4::IDENTITY,
            guard: 0.,
            covered: false,
        }
    }

    pub fn reset(&mut self, matrix: Matrix4, extent: [u32; 2]) {
        self.matrix = matrix;
        self.guard = 0.01 + SIZE as f32 / extent[0].min(extent[1]).max(1) as f32;
        self.levels[0].fill(1.);
        self.covered = false;
    }

    fn project(&self, point: Vector3) -> Option<Vector3> {
        let clip = self.matrix * Vector4::from_vector3(point, 1.);
        if clip.w <= 0. || clip.z <= -clip.w || clip.z >= clip.w {
            return None;
        }
        let ndc = clip.perspective_divide()?;
        let half = SIZE as f32 * 0.5;
        let result = Vector3::new((ndc.x + 1.) * half, (ndc.y + 1.) * half, ndc.z);
        (result.is_finite() && result.x.abs() < 1e5 && result.y.abs() < 1e5).then_some(result)
    }

    pub fn rasterize(&mut self, triangle: [Vector3; 3]) {
        let [Some(a), Some(b), Some(c)] = triangle.map(|p| self.project(p)) else {
            return;
        };
        let depth = a.z.max(b.z).max(c.z);
        let [a, b, c] = [a, b, c].map(|p| Vector2::new(p.x, p.y));
        let orientation = (b - a).cross(c - a).signum();
        let edges = [(a, b), (b, c), (c, a)].map(|(p, q)| {
            let d = (q - p) * orientation;
            let inset = (d.x.abs() + d.y.abs()) * (0.5 + self.guard);
            (p, d, inset)
        });
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        for y in lo.y as usize..(hi.y as usize).min(SIZE) {
            for x in lo.x as usize..(hi.x as usize).min(SIZE) {
                let center = Vector2::new(x as f32 + 0.5, y as f32 + 0.5);
                if edges
                    .iter()
                    .all(|&(p, d, inset)| d.cross(center - p) > inset)
                {
                    let cell = &mut self.levels[0][y * SIZE + x];
                    *cell = cell.min(depth);
                    self.covered = true;
                }
            }
        }
    }

    pub fn build(&mut self) {
        for level in 1..self.levels.len() {
            let width = SIZE >> level;
            let (before, after) = self.levels.split_at_mut(level);
            let source = &before[level - 1];
            for (i, dest) in after[0].iter_mut().enumerate() {
                let row = 2 * width;
                let k = (i / width) * 2 * row + 2 * (i % width);
                *dest = source[k]
                    .max(source[k + 1])
                    .max(source[k + row])
                    .max(source[k + row + 1]);
            }
        }
    }

    pub fn hidden(&self, center: Vector3, radius: f32) -> bool {
        let Some(bounds) = crate::Aabb::from_center_extents(center, Vector3::splat(radius)) else {
            return false;
        };
        self.hidden_bounds(bounds)
    }

    pub fn hidden_bounds(&self, bounds: crate::Aabb) -> bool {
        let mut lo = Vector3::new(f32::INFINITY, f32::INFINITY, 1.);
        let mut hi = Vector3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, -1.);
        for corner in bounds.corners() {
            let Some(point) = self.project(corner) else {
                return false;
            };
            lo = lo.min(point);
            hi = hi.max(point);
        }
        if lo.x < 0. || lo.y < 0. || hi.x >= SIZE as f32 || hi.y >= SIZE as f32 {
            return false;
        }
        let x0 = (lo.x - self.guard) as usize;
        let y0 = (lo.y - self.guard) as usize;
        let x1 = ((hi.x + self.guard) as usize).min(SIZE - 1);
        let y1 = ((hi.y + self.guard) as usize).min(SIZE - 1);
        if x0 > x1 || y0 > y1 {
            return false;
        }
        let level = (x1 - x0 + 1).min(y1 - y0 + 1).ilog2().saturating_sub(1);
        let width = SIZE >> level;
        let cells = &self.levels[level as usize];
        let limit = lo.z - BIAS;
        (y0 >> level..=y1 >> level)
            .all(|y| (x0 >> level..=x1 >> level).all(|x| cells[y * width + x] < limit))
    }
}
