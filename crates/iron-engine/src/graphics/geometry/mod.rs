mod builder;
mod compression;
mod optimization;
#[cfg(feature = "vulkan")]
pub(crate) use optimization::optimize_packed;
#[cfg(test)]
mod optimization_tests;
pub use compression::CompressedGeometry;
pub use optimization::{MeshStatistics, Meshlet, Meshlets};
mod geometry_data;
mod heightmap;
mod primitives;
mod surface;
mod terrain;
pub use builder::MeshBuilder;
pub use geometry_data::{Geometry, SurfaceVertex};
pub use heightmap::HeightMap;
pub use terrain::TerrainChunk;
#[cfg(test)]
mod terrain_tests;
#[cfg(test)]
mod tests;
