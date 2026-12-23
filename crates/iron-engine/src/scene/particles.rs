use crate::{EngineError, EngineResult, EntityId, Matrix4, Vector3};

pub const MAX_PARTICLES: usize = 1024;
pub const MAX_PARTICLE_EMITTERS: usize = 16;
pub(super) type PackedEmitter = [[f32; 4]; 6];
pub(super) const INPUT_ROWS: usize = 1 + MAX_PARTICLE_EMITTERS * 6;
pub(super) const STATE_ROWS: usize = 2 + MAX_PARTICLE_EMITTERS * 2 + MAX_PARTICLES * 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleEmitter {
    pub rate: f32,
    pub lifetime: f32,
    pub velocity: Vector3,
    pub spread: f32,
    pub acceleration: Vector3,
    pub radius: f32,
    pub color: [f32; 4],
}
impl ParticleEmitter {
    pub(super) fn encode(self, id: EntityId, world: Matrix4) -> EngineResult<PackedEmitter> {
        let p = world.w_axis.xyz();
        let v = world.transform_vector_3d(self.velocity);
        let a = self.acceleration;
        if !p.is_finite()
            || !v.is_finite()
            || !a.is_finite()
            || ![self.rate, self.lifetime, self.spread, self.radius]
                .iter()
                .all(|v| v.is_finite() && *v >= 0.)
            || self.lifetime == 0.
            || self.radius == 0.
            || !self.color.iter().all(|v| v.is_finite() && *v >= 0.)
            || self.color[3] > 1.
        {
            return Err(EngineError("Invalid particle emitter".into()));
        }
        let scene = id.scene_index();
        let index = id.index();
        Ok([
            [p.x, p.y, p.z, self.rate],
            [v.x, v.y, v.z, self.lifetime],
            [a.x, a.y, a.z, self.radius],
            self.color,
            [self.spread, 0., 0., 0.],
            [
                scene as u32,
                (scene >> 32) as u32,
                index as u32,
                (index >> 32) as u32,
            ]
            .map(f32::from_bits),
        ])
    }
}

#[derive(Default)]
pub(super) struct ParticleFrame {
    pub dt: f32,
    pub emitters: Vec<PackedEmitter>,
}
