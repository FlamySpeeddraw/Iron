use super::{BackendError, BackendResult};
use std::ffi::CString;

#[derive(Clone, Debug, PartialEq)]
pub struct DebugLabel {
    pub(super) text: CString,
    color: [f32; 4],
}

impl DebugLabel {
    pub fn new(name: &str, color: [f32; 4]) -> BackendResult<Self> {
        if !color.iter().all(|c| (0.0..=1.0).contains(c)) {
            return Err(BackendError("Expected normalized debug color".into()));
        }
        Ok(Self {
            text: label_name(name)?,
            color,
        })
    }
    pub fn name(&self) -> &str {
        self.text.to_str().unwrap()
    }
    pub fn color(&self) -> [f32; 4] {
        self.color
    }
}

pub(super) fn label_name(name: &str) -> BackendResult<CString> {
    if name.trim().is_empty() {
        return Err(BackendError("Empty debug label".into()));
    }
    CString::new(name).map_err(|_| BackendError("NUL in debug label".into()))
}

pub(super) fn unavailable() -> BackendError {
    BackendError("Graphics debug markers unavailable".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_text_and_color() {
        for name in ["", "  ", "a\0b"] {
            assert!(DebugLabel::new(name, [1.; 4]).is_err());
        }
        for c in [f32::NAN, f32::INFINITY, -0.1, 1.1] {
            assert!(DebugLabel::new("Draw", [c; 4]).is_err());
        }
        let label = DebugLabel::new("Scene", [0., 0.4, 1., 1.]).unwrap();
        assert_eq!(label.name(), "Scene");
        assert_eq!(label.color(), [0., 0.4, 1., 1.]);
    }
}
