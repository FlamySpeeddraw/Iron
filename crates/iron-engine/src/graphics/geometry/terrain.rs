use super::{Geometry, HeightMap, MeshBuilder};
use crate::{EngineError, EngineResult, Vector2, Vector3};

pub struct TerrainChunk<'a> {
    map: &'a HeightMap,
    cells: usize,
    first: [usize; 2],
    origin: Vector3,
    range: [f32; 2],
}
impl HeightMap {
    pub fn chunk_grid(&self, cells: usize) -> EngineResult<[usize; 2]> {
        if cells == 0
            || !(self.width - 1).is_multiple_of(cells)
            || !(self.depth - 1).is_multiple_of(cells)
            || cells
                .checked_mul(cells)
                .is_none_or(|n| n > u32::MAX as usize / 6)
        {
            return Err(EngineError(
                "Chunk size must divide both height map cell counts and fit mesh limits".into(),
            ));
        }
        Ok([(self.width - 1) / cells, (self.depth - 1) / cells])
    }
    pub fn chunk(&self, index: [usize; 2], cells: usize) -> EngineResult<TerrainChunk<'_>> {
        let grid = self.chunk_grid(cells)?;
        if index[0] >= grid[0] || index[1] >= grid[1] {
            return Err(EngineError("Terrain chunk outside height map".into()));
        }
        let [x, y] = index.map(|v| v * cells);
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for row in y..=y + cells {
            for col in x..=x + cells {
                let h = self.at(col, row);
                low = low.min(h);
                high = high.max(h);
            }
        }
        let mut origin = self.position(x, y) * 0.5 + self.position(x + cells, y + cells) * 0.5;
        origin.y = low.midpoint(high);
        Ok(TerrainChunk {
            map: self,
            cells,
            first: [x, y],
            origin,
            range: [low, high],
        })
    }
}

impl TerrainChunk<'_> {
    pub fn origin(&self) -> Vector3 {
        self.origin
    }
    pub fn index(&self) -> [usize; 2] {
        self.first.map(|v| v / self.cells)
    }
    pub fn elevation_range(&self) -> [f32; 2] {
        self.range
    }
    fn vertex(&self, builder: &mut MeshBuilder, x: usize, y: usize) -> EngineResult<u32> {
        let x = self.first[0] + x;
        let y = self.first[1] + y;
        let uv = Vector2::new(
            x as f32 / (self.map.width - 1) as f32,
            y as f32 / (self.map.depth - 1) as f32,
        );
        let (n, t) = self.map.frame(x, y)?;
        builder.add_framed(self.map.position(x, y) - self.origin, uv, n, t)
    }
    pub fn geometry(&self, level: u32) -> EngineResult<Geometry> {
        let step = 1usize
            .checked_shl(level)
            .filter(|s| self.cells.is_multiple_of(*s))
            .ok_or_else(|| EngineError("Terrain LOD stride must divide chunk size".into()))?;
        let n = self.cells / step;
        let boundary = if step == 1 {
            0
        } else if n == 1 {
            1
        } else {
            4 * (n - 1)
        };
        let extra = 4 * (self.cells - n);
        let triangles = 2 * n * n + 2 * boundary + extra;
        let mut builder =
            MeshBuilder::with_capacity((n + 1) * (n + 1) + boundary + extra, 3 * triangles)?;
        for y in 0..=n {
            for x in 0..=n {
                self.vertex(&mut builder, x * step, y * step)?;
            }
        }
        for row in 0..n {
            for col in 0..n {
                let a = (row * (n + 1) + col) as u32;
                let d = a + n as u32 + 1;
                let corners = [a, a + 1, d + 1, d];
                let edges = [row == 0, col + 1 == n, row + 1 == n, col == 0];
                if step == 1 || !edges.contains(&true) {
                    builder.add_triangle([a, a + 1, d + 1])?;
                    builder.add_triangle([a, d + 1, d])?;
                    continue;
                }
                let x = col * step;
                let y = row * step;
                let center = self.vertex(&mut builder, x + step / 2, y + step / 2)?;
                for side in 0..4 {
                    let mut last = corners[side];
                    if edges[side] {
                        for k in 1..step {
                            let (u, v) = match side {
                                0 => (k, 0),
                                1 => (step, k),
                                2 => (step - k, step),
                                _ => (0, step - k),
                            };
                            let next = self.vertex(&mut builder, x + u, y + v)?;
                            builder.add_triangle([center, last, next])?;
                            last = next;
                        }
                    }
                    builder.add_triangle([center, last, corners[(side + 1) % 4]])?;
                }
            }
        }
        Ok(builder.finish())
    }
}
