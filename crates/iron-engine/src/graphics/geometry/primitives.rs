use super::{Geometry, MeshBuilder, surface::grid};
use crate::{EngineError, EngineResult, Vector2, Vector3};
use std::f32::consts::{PI, TAU};

fn dimensions(values: &[f32]) -> EngineResult<()> {
    if values.iter().any(|&v| !v.is_finite() || v <= 0.) {
        return Err(EngineError("Expected finite positive dimensions".into()));
    }
    Ok(())
}
fn circle(u: f32) -> (Vector3, Vector3) {
    let (s, c) = if u == 1. {
        (0., 1.)
    } else {
        (TAU * u).sin_cos()
    };
    (Vector3::new(s, 0., c), Vector3::new(c, 0., -s))
}

impl Geometry {
    pub fn plane(width: f32, depth: f32, columns: u32, rows: u32) -> EngineResult<Self> {
        dimensions(&[width, depth])?;
        Self::parametric(columns, rows, |uv| {
            Vector3::new((uv.x - 0.5) * width, 0., (0.5 - uv.y) * depth)
        })
    }
    pub fn cuboid(half_extents: Vector3) -> EngineResult<Self> {
        dimensions(&half_extents.to_array())?;
        let mut builder = MeshBuilder::with_capacity(24, 36)?;
        for axis in 0..3 {
            for sign in [-1., 1.] {
                let mut corners = [0; 4];
                for (index, (u, v)) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
                    .into_iter()
                    .enumerate()
                {
                    let mut p = half_extents.to_array();
                    p[axis] *= sign;
                    p[(axis + 1) % 3] *= (2. * u - 1.) * sign;
                    p[(axis + 2) % 3] *= 2. * v - 1.;
                    corners[index] =
                        builder.add_vertex(Vector3::from_array(p), Vector2::new(u, v))?;
                }
                let [a, b, c, d] = corners;
                builder.add_triangle([a, b, c])?;
                builder.add_triangle([a, c, d])?;
            }
        }
        builder.build()
    }
    pub fn uv_sphere(radius: f32, segments: u32, stacks: u32) -> EngineResult<Self> {
        dimensions(&[radius])?;
        if segments < 3 || stacks < 2 {
            return Err(EngineError(
                "Sphere requires three segments and two stacks".into(),
            ));
        }
        Ok(grid(segments, stacks, true, |builder, uv| {
            let (radial, tangent) = circle(uv.x);
            let normal = if uv.y == 0. {
                -Vector3::Y
            } else if uv.y == 1. {
                Vector3::Y
            } else {
                let (s, c) = ((uv.y - 0.5) * PI).sin_cos();
                radial * c + Vector3::Y * s
            };
            builder
                .add_framed(normal * radius, uv, normal, tangent)
                .map(|_| ())
        })?
        .finish())
    }
    pub fn torus(
        major_radius: f32,
        minor_radius: f32,
        segments: u32,
        sides: u32,
    ) -> EngineResult<Self> {
        dimensions(&[major_radius, minor_radius])?;
        if minor_radius >= major_radius || segments < 3 || sides < 3 {
            return Err(EngineError(
                "Invalid ring torus radii or subdivisions".into(),
            ));
        }
        Ok(grid(segments, sides, false, |builder, uv| {
            let (radial, tangent) = circle(uv.x);
            let (tube, _) = circle(uv.y);
            let normal = radial * tube.z + Vector3::Y * tube.x;
            builder
                .add_framed(
                    radial * major_radius + normal * minor_radius,
                    uv,
                    normal,
                    tangent,
                )
                .map(|_| ())
        })?
        .finish())
    }
}
