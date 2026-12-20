use crate::{EngineResult, RenderContext};

use super::PostProcessPass;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PostProcessEffect {
    Grayscale,
    Inversion,
    Blur,
    EdgeDetection,
    Vignette,
}

impl PostProcessEffect {
    pub const COUNT: usize = 5;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Grayscale,
        Self::Inversion,
        Self::Blur,
        Self::EdgeDetection,
        Self::Vignette,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Grayscale => "Grayscale",
            Self::Inversion => "Inversion",
            Self::Blur => "Gaussian Blur",
            Self::EdgeDetection => "Edge Detection",
            Self::Vignette => "Vignette",
        }
    }

    pub const fn fragment_source(self) -> &'static str {
        match self {
            Self::Grayscale => {
                include_str!("../../../assets/shaders/post_processing/grayscale.frag.glsl")
            }

            Self::Inversion => {
                include_str!("../../../assets/shaders/post_processing/inversion.frag.glsl")
            }

            Self::Blur => include_str!("../../../assets/shaders/post_processing/blur.frag.glsl"),

            Self::EdgeDetection => {
                include_str!("../../../assets/shaders/post_processing/edge_detection.frag.glsl")
            }

            Self::Vignette => {
                include_str!("../../../assets/shaders/post_processing/vignette.frag.glsl")
            }
        }
    }

    pub fn create_pass(self, ctx: &mut RenderContext<'_>) -> EngineResult<PostProcessPass> {
        PostProcessPass::new(ctx, self.fragment_source())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_count() {
        assert_eq!(PostProcessEffect::ALL.len(), PostProcessEffect::COUNT,);
    }

    #[test]
    fn effect_names() {
        for effect in PostProcessEffect::ALL {
            assert!(!effect.name().is_empty());
        }
    }

    #[test]
    fn valid_fragment_sources() {
        for effect in PostProcessEffect::ALL {
            let source = effect.fragment_source();

            assert!(source.contains("#version"));
            assert!(source.contains("uInputTexture"));
            assert!(source.contains("void main"));
        }
    }
}
