use super::{DrawMode, Mesh, SceneRenderer};
use crate::{
    EngineError, EngineResult, EnvironmentMap, SceneTargetSupport, backend::RendererBackend,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsQuality {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityFallback {
    GeometryTargetUnavailable,
    TemporalHistoryUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualitySelection {
    pub requested: GraphicsQuality,
    pub selected: GraphicsQuality,
    pub fallback: Option<QualityFallback>,
}

impl GraphicsQuality {
    pub fn select(self, targets: SceneTargetSupport) -> EngineResult<QualitySelection> {
        if !targets.hdr {
            return Err(EngineError(
                "Scene rendering requires a sampled RGBA16F color attachment".into(),
            ));
        }
        let (selected, fallback) = match self {
            Self::Low => (Self::Low, None),
            _ if !targets.geometry => (Self::Low, Some(QualityFallback::GeometryTargetUnavailable)),
            Self::High if !targets.history => (
                Self::Medium,
                Some(QualityFallback::TemporalHistoryUnavailable),
            ),
            _ => (self, None),
        };
        Ok(QualitySelection {
            requested: self,
            selected,
            fallback,
        })
    }
}

impl SceneRenderer {
    pub fn with_quality(
        backend: &mut dyn RendererBackend,
        meshes: &[&Mesh],
        capacity: usize,
        mode: DrawMode,
        environment: Option<&EnvironmentMap>,
        quality: GraphicsQuality,
    ) -> EngineResult<(Self, QualitySelection)> {
        let selection = quality.select(backend.capabilities()?.targets)?;
        let build = match selection.selected {
            GraphicsQuality::Low => Self::from_meshes,
            GraphicsQuality::Medium => Self::deferred_ssao,
            GraphicsQuality::High => Self::deferred_global_illumination,
        };
        Ok((
            build(backend, meshes, capacity, mode, environment)?,
            selection,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GraphicsQuality::*;
    #[test]
    fn selects_only_supported_scene_targets() {
        for geometry in [false, true] {
            for history in [false, true] {
                let targets = SceneTargetSupport {
                    hdr: true,
                    geometry,
                    history,
                };
                for requested in [Low, Medium, High] {
                    let choice = requested.select(targets).unwrap();
                    assert_eq!(choice.requested, requested);
                    assert_eq!(
                        choice.selected,
                        if !geometry {
                            Low
                        } else if !history && requested == High {
                            Medium
                        } else {
                            requested
                        }
                    );
                    assert_eq!(choice.fallback.is_some(), choice.selected != requested);
                    assert!(
                        requested
                            .select(SceneTargetSupport {
                                hdr: false,
                                ..targets
                            })
                            .is_err()
                    );
                }
            }
        }
    }
    #[test]
    fn fallback_identifies_missing_requirement() {
        let mut targets = SceneTargetSupport {
            hdr: true,
            ..Default::default()
        };
        assert_eq!(
            High.select(targets).unwrap().fallback,
            Some(QualityFallback::GeometryTargetUnavailable)
        );
        targets.geometry = true;
        assert_eq!(
            High.select(targets).unwrap().fallback,
            Some(QualityFallback::TemporalHistoryUnavailable)
        );
    }
}
