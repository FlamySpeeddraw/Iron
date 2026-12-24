use super::{Geometry, SurfaceVertex};
use crate::{EngineError, EngineResult, Vector2, Vector3, Vector4};

impl SurfaceVertex {
    pub(super) fn packed(&self) -> [f32; 12] {
        let [x, y, z] = self.position.to_array();
        let [nx, ny, nz] = self.normal.to_array();
        let [tx, ty, tz, w] = self.tangent.to_array();
        [x, y, z, nx, ny, nz, tx, ty, tz, w, self.uv.x, self.uv.y]
    }
    pub(super) fn unpack([x, y, z, nx, ny, nz, tx, ty, tz, w, u, v]: [f32; 12]) -> Self {
        Self {
            position: Vector3::new(x, y, z),
            normal: Vector3::new(nx, ny, nz),
            tangent: Vector4::new(tx, ty, tz, w),
            uv: Vector2::new(u, v),
        }
    }
}
impl meshopt::DecodePosition for SurfaceVertex {
    fn decode_position(&self) -> [f32; 3] {
        self.position.to_array()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MeshStatistics {
    pub vertices: usize,
    pub triangles: usize,
    pub simulated_transforms: u32,
    pub simulated_fetch_bytes: u32,
}

pub struct Meshlets(meshopt::Meshlets);
pub struct Meshlet<'a> {
    pub vertices: &'a [u32],
    pub triangles: &'a [[u8; 3]],
}
impl Meshlets {
    pub fn iter(&self) -> impl Iterator<Item = Meshlet<'_>> {
        self.0.iter().map(|m| Meshlet {
            vertices: m.vertices,
            triangles: m.triangles.as_chunks::<3>().0,
        })
    }
}
impl Geometry {
    pub fn statistics(&self) -> MeshStatistics {
        let vertices = self.vertices.len();
        let cache = meshopt::analyze_vertex_cache(&self.indices, vertices, 16, 0, 0);
        let fetch = meshopt::analyze_vertex_fetch(&self.indices, vertices, 48);
        MeshStatistics {
            vertices,
            triangles: self.triangle_count(),
            simulated_transforms: cache.vertices_transformed,
            simulated_fetch_bytes: fetch.bytes_fetched,
        }
    }
    pub fn optimized(&self) -> Self {
        self.reorder(&self.indices)
    }
    fn reorder(&self, input: &[u32]) -> Self {
        let packed: Vec<_> = self.vertices.iter().map(SurfaceVertex::packed).collect();
        let (data, indices) = optimize_packed(&packed, Some(input));
        let vertices = data.into_iter().map(SurfaceVertex::unpack).collect();
        Self { vertices, indices }
    }
    pub fn simplified(
        &self,
        triangles: usize,
        max_error: f32,
        lock_border: bool,
    ) -> EngineResult<(Self, f32)> {
        if triangles == 0
            || triangles > self.triangle_count()
            || !max_error.is_finite()
            || max_error < 0.
        {
            return Err(EngineError(
                "Invalid simplification target or relative error".into(),
            ));
        }
        let options = if lock_border {
            meshopt::SimplifyOptions::LockBorder
        } else {
            meshopt::SimplifyOptions::empty()
        };
        let mut error = 0.;
        let indices = meshopt::simplify_decoder(
            &self.indices,
            &self.vertices,
            triangles * 3,
            max_error,
            options,
            Some(&mut error),
        );
        if indices.is_empty() || !error.is_finite() {
            return Err(EngineError(
                "Simplification produced no usable surface".into(),
            ));
        }
        Ok((self.reorder(&indices), error))
    }
    pub fn meshlets(&self) -> Meshlets {
        Meshlets(meshopt::build_meshlets_scan(
            &self.indices,
            self.vertices.len(),
            64,
            124,
        ))
    }
}

pub(crate) fn optimize_packed<const N: usize>(
    packed: &[[f32; N]],
    input: Option<&[u32]>,
) -> (Vec<[f32; N]>, Vec<u32>)
where
    [f32; N]: Default,
{
    let (count, remap) = meshopt::generate_vertex_remap(packed, input);
    let mut indices = meshopt::remap_index_buffer(input, packed.len(), &remap);
    let mut data = meshopt::remap_vertex_buffer(packed, count, &remap);
    meshopt::optimize_vertex_cache_in_place(&mut indices, count);
    let used = meshopt::optimize_vertex_fetch_in_place(&mut indices, &mut data);
    data.truncate(used);
    (data, indices)
}
