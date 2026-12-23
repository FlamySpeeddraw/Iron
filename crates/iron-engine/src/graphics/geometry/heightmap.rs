use crate::{EngineError, EngineResult, Vector3};

pub struct HeightMap {
    pub(super) width: usize,
    pub(super) depth: usize,
    pub(super) spacing: f32,
    samples: Vec<f32>,
}
impl HeightMap {
    pub fn new(width: usize, depth: usize, spacing: f32, samples: Vec<f32>) -> EngineResult<Self> {
        if width < 2
            || depth < 2
            || width.checked_mul(depth) != Some(samples.len())
            || !spacing.is_finite()
            || spacing <= 0.
            || !(spacing * width.max(depth) as f32).is_finite()
            || samples.iter().any(|h| !h.is_finite())
        {
            return Err(EngineError(
                "Invalid height map dimensions, spacing or elevations".into(),
            ));
        }
        Ok(Self {
            width,
            depth,
            spacing,
            samples,
        })
    }
    pub fn dimensions(&self) -> [usize; 2] {
        [self.width, self.depth]
    }
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
    pub fn spacing(&self) -> f32 {
        self.spacing
    }
    pub fn height(&self, x: usize, row: usize) -> Option<f32> {
        (x < self.width && row < self.depth).then(|| self.at(x, row))
    }
    pub(super) fn at(&self, x: usize, row: usize) -> f32 {
        self.samples[row * self.width + x]
    }
    pub(super) fn position(&self, x: usize, row: usize) -> Vector3 {
        Vector3::new(
            (x as f32 - (self.width - 1) as f32 * 0.5) * self.spacing,
            self.at(x, row),
            ((self.depth - 1) as f32 * 0.5 - row as f32) * self.spacing,
        )
    }
    pub(super) fn frame(&self, x: usize, row: usize) -> EngineResult<(Vector3, Vector3)> {
        let left = x.saturating_sub(1);
        let right = (x + 1).min(self.width - 1);
        let top = row.saturating_sub(1);
        let bottom = (row + 1).min(self.depth - 1);
        let dx =
            (self.at(right, row) - self.at(left, row)) / ((right - left) as f32 * self.spacing);
        let dv = (self.at(x, bottom) - self.at(x, top)) / ((bottom - top) as f32 * self.spacing);
        let normal = Vector3::new(-dx, 1., dv)
            .try_normalized()
            .ok_or_else(|| EngineError("Height gradient overflow".into()))?;
        Ok((normal, Vector3::new(1., dx, 0.).normalized()))
    }
}
