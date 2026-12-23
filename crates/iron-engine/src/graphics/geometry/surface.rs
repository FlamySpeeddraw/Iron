use super::{Geometry, MeshBuilder};
use crate::{EngineError, EngineResult, Vector2, Vector3};

pub(super) fn grid(
    columns: u32,
    rows: u32,
    poles: bool,
    mut sample: impl FnMut(&mut MeshBuilder, Vector2) -> EngineResult<()>,
) -> EngineResult<MeshBuilder> {
    let indices = columns
        .checked_mul(rows)
        .and_then(|n| n.checked_mul(6))
        .filter(|&n| n > 0)
        .ok_or_else(|| EngineError("Invalid surface subdivision count".into()))?;
    let vertices = (columns + 1) as usize * (rows + 1) as usize;
    let mut builder = MeshBuilder::with_capacity(vertices, indices as usize)?;
    let mut previous = 0;
    let mut start = 0;
    for y in 0..=rows {
        let pole = poles && (y == 0 || y == rows);
        let width = if pole { columns } else { columns + 1 };
        for x in 0..width {
            let u = (x as f32 + if pole { 0.5 } else { 0. }) / columns as f32;
            sample(&mut builder, Vector2::new(u, y as f32 / rows as f32))?;
        }
        if y > 0 {
            for x in 0..columns {
                let a = previous + x;
                let c = start + x;
                if poles && y == 1 {
                    builder.add_triangle([a, c + 1, c])?;
                } else if poles && y == rows {
                    builder.add_triangle([a, a + 1, c])?;
                } else {
                    builder.add_triangle([a, a + 1, c + 1])?;
                    builder.add_triangle([a, c + 1, c])?;
                }
            }
        }
        previous = start;
        start += width;
    }
    Ok(builder)
}

impl Geometry {
    pub fn parametric(
        columns: u32,
        rows: u32,
        mut position: impl FnMut(Vector2) -> Vector3,
    ) -> EngineResult<Self> {
        grid(columns, rows, false, |builder, uv| {
            builder.add_vertex(position(uv), uv)?;
            Ok(())
        })?
        .build()
    }
}
