use super::{Instance, LodChain, LodLevel, LodMetric, Material, Mesh, SceneRenderer};
use crate::{EngineError, EngineResult, HeightMap, TerrainChunk};

pub struct Terrain {
    meshes: Vec<Mesh>,
    instances: Vec<Instance>,
    distances: Vec<f32>,
    hysteresis: f32,
}
impl Terrain {
    pub fn new(
        map: &HeightMap,
        cells: usize,
        distances: &[f32],
        hysteresis: f32,
        mut material: impl FnMut(&TerrainChunk<'_>) -> Material,
    ) -> EngineResult<Self> {
        let [cols, rows] = map.chunk_grid(cells)?;
        if distances.len() >= usize::BITS as usize
            || !cells.is_multiple_of(1usize << distances.len())
            || (!distances.is_empty() && cells < 4)
        {
            return Err(EngineError(
                "Invalid terrain LOD count for chunk size".into(),
            ));
        }
        if !distances.is_empty() {
            Self::chain(0, distances, hysteresis)?;
        }
        let mut instances = Vec::with_capacity(cols * rows);
        let mut meshes = Vec::with_capacity(cols * rows * (1 + distances.len()));
        let mut total = 0u32;
        for row in 0..rows {
            for col in 0..cols {
                let chunk = map.chunk([col, row], cells)?;
                instances.push(Instance {
                    mesh: meshes.len(),
                    position: chunk.origin().to_array(),
                    scale: 1.,
                    yaw: 0.,
                    material: material(&chunk),
                });
                for level in 0..=distances.len() {
                    let geometry = chunk.geometry(level as u32)?;
                    total = total
                        .checked_add(geometry.indices().len() as u32)
                        .ok_or_else(|| EngineError("Terrain vertex count overflow".into()))?;
                    meshes.push(Mesh::from_indexed_geometry(&geometry)?);
                }
            }
        }
        Ok(Self {
            meshes,
            instances,
            distances: distances.to_vec(),
            hysteresis,
        })
    }
    fn chain(base: usize, distances: &[f32], hysteresis: f32) -> EngineResult<LodChain> {
        let levels = distances
            .iter()
            .enumerate()
            .map(|(i, &threshold)| LodLevel {
                mesh: base + i + 1,
                threshold,
            })
            .collect();
        LodChain::new(LodMetric::Distance, levels, hysteresis)
    }
    pub fn meshes(&self) -> &[Mesh] {
        &self.meshes
    }
    pub fn instances(&self) -> &[Instance] {
        &self.instances
    }
    pub fn configure_lod(&self, renderer: &mut SceneRenderer) -> EngineResult<()> {
        if !self.distances.is_empty() {
            for instance in &self.instances {
                renderer.set_lod(
                    instance.mesh,
                    Some(Self::chain(
                        instance.mesh,
                        &self.distances,
                        self.hysteresis,
                    )?),
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn material(chunk: &TerrainChunk<'_>) -> Material {
        Material {
            albedo: [chunk.index()[0] as f32, 0., 0.],
            metallic: 0.,
            roughness: 0.9,
            emission: 0.,
        }
    }
    #[test]
    fn each_chunk_uses_one_material_and_descending_lods() {
        let map = HeightMap::new(9, 5, 1., vec![0.; 45]).unwrap();
        let terrain = Terrain::new(&map, 4, &[8., 16.], 0.1, material).unwrap();
        assert_eq!(terrain.instances().len(), 2);
        assert_eq!(terrain.meshes().len(), 6);
        for (i, chunk) in terrain.instances().iter().enumerate() {
            assert_eq!(chunk.mesh, i * 3);
            assert_eq!(chunk.material.albedo[0], i as f32);
            let levels = &terrain.meshes()[chunk.mesh..chunk.mesh + 3];
            assert!(
                levels
                    .windows(2)
                    .all(|pair| pair[0].draw_count() > pair[1].draw_count())
            );
        }
    }
    #[test]
    fn rejects_bad_lod_settings() {
        let map = HeightMap::new(9, 9, 1., vec![0.; 81]).unwrap();
        for (cells, thresholds, hysteresis) in [
            (2, vec![1.], 0.),
            (4, vec![1., 2., 3.], 0.),
            (8, vec![8., 4.], 0.),
            (8, vec![1.], 1.),
        ] {
            assert!(Terrain::new(&map, cells, &thresholds, hysteresis, material).is_err());
        }
    }
}
