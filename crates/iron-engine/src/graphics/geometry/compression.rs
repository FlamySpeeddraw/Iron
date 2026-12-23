use super::{Geometry, SurfaceVertex};
use crate::{EngineError, EngineResult};

pub struct CompressedGeometry {
    vertex_count: usize,
    index_count: usize,
    vertices: Vec<u8>,
    indices: Vec<u8>,
}
fn codec_error(error: meshopt::Error) -> EngineError {
    EngineError(format!("Mesh codec: {error}"))
}
impl Geometry {
    pub fn compress(&self) -> EngineResult<CompressedGeometry> {
        let packed: Vec<_> = self.vertices.iter().map(SurfaceVertex::packed).collect();
        let vertices = meshopt::encode_vertex_buffer(&packed).map_err(codec_error)?;
        let indices = meshopt::encode_index_sequence(&self.indices, self.vertices.len())
            .map_err(codec_error)?;
        if vertices.is_empty() || indices.is_empty() {
            return Err(EngineError("Empty compressed geometry".into()));
        }
        Ok(CompressedGeometry {
            vertices,
            indices,
            vertex_count: self.vertices.len(),
            index_count: self.indices.len(),
        })
    }
}
impl CompressedGeometry {
    pub fn encoded_bytes(&self) -> usize {
        self.vertices.len() + self.indices.len()
    }
    pub fn decode(&self) -> EngineResult<Geometry> {
        let packed = meshopt::decode_vertex_buffer::<[f32; 12]>(&self.vertices, self.vertex_count)
            .map_err(codec_error)?;
        let indices = meshopt::decode_index_sequence::<u32>(&self.indices, self.index_count)
            .map_err(codec_error)?;
        if indices.iter().any(|&i| i as usize >= self.vertex_count) {
            return Err(EngineError("Decoded mesh index out of bounds".into()));
        }
        let vertices = packed.into_iter().map(SurfaceVertex::unpack).collect();
        Ok(Geometry { vertices, indices })
    }
}
