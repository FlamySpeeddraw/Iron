use super::{HEADER, Mesh};
use crate::backend::{Draw, IndexFormat};

pub(super) struct IndexLayout {
    pub vertices: u64,
    pub rows: u64,
    pub bits: u32,
}
impl IndexLayout {
    pub fn new(meshes: &[&Mesh], corners: u32) -> Self {
        let vertices = meshes.iter().map(|m| m.vertex_count() as u64).sum();
        let bits = if meshes.iter().all(|m| m.indices().is_empty()) {
            0
        } else if vertices <= 65536 {
            16
        } else {
            32
        };
        let rows = (u64::from(corners) * u64::from(bits)).div_ceil(128);
        Self {
            vertices,
            rows,
            bits,
        }
    }
    pub fn draw(&self, start: u64) -> Draw {
        Draw::IndexedIndirect {
            offset: 0,
            index_offset: HEADER * 4 + start as usize * 16,
            format: if self.bits == 16 {
                IndexFormat::U16
            } else {
                IndexFormat::U32
            },
        }
    }
    pub fn append(&self, meshes: &[&Mesh], words: &mut Vec<[u8; 4]>) {
        if self.bits == 0 {
            return;
        }
        let start = words.len();
        let mut base = 0u32;
        let mut pending: Option<u32> = None;
        for mesh in meshes {
            for i in 0..mesh.draw_count() {
                let id = base + mesh.vertex_index(i);
                if self.bits == 32 {
                    words.push(id.to_ne_bytes());
                } else if let Some(low) = pending.take() {
                    words.push((low | (id << 16)).to_ne_bytes());
                } else {
                    pending = Some(id);
                }
            }
            base += mesh.vertex_count() as u32;
        }
        if let Some(low) = pending {
            words.push(low.to_ne_bytes());
        }
        words.resize(start + self.rows as usize * 4, [0; 4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Geometry, Vertex};
    #[test]
    fn odd_mesh_boundary_preserves_absolute_indices() {
        let first = Mesh::new(vec![
            Vertex {
                position: [0.; 3],
                normal: [0., 1., 0.]
            };
            3
        ])
        .unwrap();
        let plane = Mesh::from_indexed_geometry(&Geometry::plane(1., 1., 1, 1).unwrap()).unwrap();
        let meshes = [&first, &plane];
        let layout = IndexLayout::new(&meshes, 9);
        assert_eq!(layout.bits, 16);
        let mut words = Vec::new();
        layout.append(&meshes, &mut words);
        let mut expected = vec![0, 1, 2];
        expected.extend(plane.indices().iter().map(|&i| i + 3));
        for (i, index) in expected.into_iter().enumerate() {
            assert_eq!(
                (u32::from_ne_bytes(words[i / 2]) >> ((i % 2) * 16)) & 65535,
                index
            );
        }
        assert_eq!(words.len(), 8);
    }
    #[test]
    fn indexed_commands_validate_alignment_and_overflow() {
        let command = |offset, index_offset| Draw::IndexedIndirect {
            offset,
            index_offset,
            format: IndexFormat::U32,
        };
        assert!(command(0, 20).validate(32).is_ok());
        for draw in [
            command(0, 21),
            command(1, 20),
            command(16, 20),
            command(0, 24),
            command(usize::MAX - 3, 20),
            command(0, usize::MAX - 3),
        ] {
            assert!(draw.validate(32).is_err());
        }
    }
}
