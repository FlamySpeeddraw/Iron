use super::LightComponent;
use crate::{EngineError, EngineResult, LightAttenuation, Vector3};

pub(super) const MAX_LIGHTS: usize = 128;

pub(super) fn primary(lights: &[LightComponent]) -> Option<(usize, Vector3)> {
    lights
        .iter()
        .enumerate()
        .find_map(|(i, light)| match light {
            LightComponent::Directional(l) => Some((i, l.direction)),
            _ => None,
        })
}

pub(super) fn encode(light: &LightComponent) -> EngineResult<[[f32; 4]; 4]> {
    let (source, kind, color, intensity, attenuation, axis, inner, outer) = match light {
        LightComponent::Directional(l) => (
            l.direction,
            0.,
            l.color,
            l.intensity,
            LightAttenuation::NONE,
            Vector3::ZERO,
            0.,
            0.,
        ),
        LightComponent::Point(l) => (
            l.position,
            1.,
            l.color,
            l.intensity,
            l.attenuation,
            Vector3::ZERO,
            0.,
            0.,
        ),
        LightComponent::Spot(l) => (
            l.position,
            2.,
            l.color,
            l.intensity,
            l.attenuation,
            l.direction,
            l.inner_cutoff(),
            l.outer_cutoff(),
        ),
    };
    let data = [
        [source.x, source.y, source.z, kind],
        [color.x, color.y, color.z, intensity],
        [
            attenuation.constant,
            attenuation.linear,
            attenuation.quadratic,
            inner,
        ],
        [axis.x, axis.y, axis.z, outer],
    ];
    if !data.iter().flatten().all(|v| v.is_finite())
        || intensity < 0.
        || !(color * intensity).is_finite()
    {
        return Err(EngineError("Invalid light parameters".into()));
    }
    Ok(data)
}
