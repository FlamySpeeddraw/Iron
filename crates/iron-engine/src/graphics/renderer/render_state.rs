use glow::HasContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PolygonMode {
    Fill,
    Line,
    Point,
}

impl PolygonMode {
    fn to_gl(self) -> u32 {
        match self {
            Self::Fill => glow::FILL,
            Self::Line => glow::LINE,
            Self::Point => glow::POINT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CullMode {
    None,
    Front,
    Back,
    FrontAndBack,
}

impl CullMode {
    fn to_gl(self) -> Option<u32> {
        match self {
            Self::None => None,
            Self::Front => Some(glow::FRONT),
            Self::Back => Some(glow::BACK),
            Self::FrontAndBack => Some(glow::FRONT_AND_BACK),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrontFace {
    Clockwise,
    CounterClockwise,
}

impl FrontFace {
    fn to_gl(self) -> u32 {
        match self {
            Self::Clockwise => glow::CW,
            Self::CounterClockwise => glow::CCW,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DepthFunction {
    Never,
    Less,
    Equal,
    LessOrEqual,
    Greater,
    NotEqual,
    GreaterOrEqual,
    Always,
}

impl DepthFunction {
    fn to_gl(self) -> u32 {
        match self {
            Self::Never => glow::NEVER,
            Self::Less => glow::LESS,
            Self::Equal => glow::EQUAL,
            Self::LessOrEqual => glow::LEQUAL,
            Self::Greater => glow::GREATER,
            Self::NotEqual => glow::NOTEQUAL,
            Self::GreaterOrEqual => glow::GEQUAL,
            Self::Always => glow::ALWAYS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlendMode {
    Disabled,
    Alpha,
    Additive,
    Multiply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderState {
    pub polygon_mode: PolygonMode,
    pub cull_mode: CullMode,
    pub front_face: FrontFace,
    pub depth_test: bool,
    pub depth_write: bool,
    pub depth_function: DepthFunction,
    pub blend_mode: BlendMode,
}

impl Default for RenderState {
    fn default() -> Self {
        Self {
            polygon_mode: PolygonMode::Fill,
            cull_mode: CullMode::None,
            front_face: FrontFace::CounterClockwise,
            depth_test: true,
            depth_write: true,
            depth_function: DepthFunction::Less,
            blend_mode: BlendMode::Disabled,
        }
    }
}

impl RenderState {
    pub(crate) fn apply(&self, gl: &glow::Context, previous: Option<&Self>) {
        unsafe {
            if previous.map(|s| s.polygon_mode) != Some(self.polygon_mode) {
                gl.polygon_mode(glow::FRONT_AND_BACK, self.polygon_mode.to_gl());
            }

            if previous.map(|s| s.cull_mode) != Some(self.cull_mode) {
                match self.cull_mode.to_gl() {
                    Some(mode) => {
                        if previous.is_none_or(|s| s.cull_mode == CullMode::None) {
                            gl.enable(glow::CULL_FACE);
                        }
                        gl.cull_face(mode);
                    }

                    None => gl.disable(glow::CULL_FACE),
                }
            }

            if previous.map(|s| s.front_face) != Some(self.front_face) {
                gl.front_face(self.front_face.to_gl());
            }

            if previous.map(|s| s.depth_test) != Some(self.depth_test) {
                if self.depth_test {
                    gl.enable(glow::DEPTH_TEST);
                } else {
                    gl.disable(glow::DEPTH_TEST);
                }
            }

            if previous.map(|s| s.depth_write) != Some(self.depth_write) {
                gl.depth_mask(self.depth_write);
            }

            if previous.map(|s| s.depth_function) != Some(self.depth_function) {
                gl.depth_func(self.depth_function.to_gl());
            }

            if previous.map(|s| s.blend_mode) != Some(self.blend_mode) {
                self.apply_blending(gl, previous);
            }
        }
    }

    fn apply_blending(&self, gl: &glow::Context, previous: Option<&Self>) {
        unsafe {
            if self.blend_mode == BlendMode::Disabled {
                gl.disable(glow::BLEND);

                return;
            }

            if previous.is_none_or(|s| s.blend_mode == BlendMode::Disabled) {
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
            }

            match self.blend_mode {
                BlendMode::Disabled => {}

                BlendMode::Alpha => {
                    gl.blend_func_separate(
                        glow::SRC_ALPHA,
                        glow::ONE_MINUS_SRC_ALPHA,
                        glow::ONE,
                        glow::ONE_MINUS_SRC_ALPHA,
                    );
                }

                BlendMode::Additive => {
                    gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE, glow::ZERO, glow::ONE);
                }

                BlendMode::Multiply => {
                    gl.blend_func_separate(glow::DST_COLOR, glow::ZERO, glow::ZERO, glow::ONE);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_render_state() {
        let state = RenderState::default();

        assert!(state.depth_test);
        assert!(state.depth_write);

        assert_eq!(state.polygon_mode, PolygonMode::Fill);

        assert_eq!(state.cull_mode, CullMode::None);

        assert_eq!(state.front_face, FrontFace::CounterClockwise);

        assert_eq!(state.depth_function, DepthFunction::Less);

        assert_eq!(state.blend_mode, BlendMode::Disabled);
    }

    #[test]
    fn identical_states_are_equal() {
        assert_eq!(RenderState::default(), RenderState::default());
    }

    #[test]
    fn modified_state_is_different() {
        let first = RenderState::default();

        let second = RenderState {
            polygon_mode: PolygonMode::Line,
            ..first
        };

        assert_ne!(first, second);
    }

    #[test]
    fn culling_disabled_has_no_gl_mode() {
        assert_eq!(CullMode::None.to_gl(), None);
    }

    #[test]
    fn polygon_mode_conversion() {
        assert_eq!(PolygonMode::Fill.to_gl(), glow::FILL);

        assert_eq!(PolygonMode::Line.to_gl(), glow::LINE);

        assert_eq!(PolygonMode::Point.to_gl(), glow::POINT);
    }
}
