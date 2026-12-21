use crate::{EngineError, EngineResult, OpenGlVersion};
use glow::HasContext;
use std::ffi::c_void;

type Arrays = unsafe extern "system" fn(u32, *const c_void, i32, i32);
type Elements = unsafe extern "system" fn(u32, u32, *const c_void, i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndirectCapabilities {
    pub draw: bool,
    pub multi_draw: bool,
    pub dispatch: bool,
}
pub(crate) struct IndirectFunctions {
    arrays: Option<Arrays>,
    elements: Option<Elements>,
    pub capabilities: IndirectCapabilities,
}
impl IndirectFunctions {
    pub(crate) fn load(
        version: OpenGlVersion,
        mut load: impl FnMut(&str) -> *const c_void,
    ) -> Self {
        let core = version >= OpenGlVersion::V4_3;
        let arrays = load("glMultiDrawArraysIndirect");
        let elements = load("glMultiDrawElementsIndirect");
        let draw = core
            && !load("glDrawArraysIndirect").is_null()
            && !load("glDrawElementsIndirect").is_null();
        let capabilities = IndirectCapabilities {
            draw,
            multi_draw: draw && !arrays.is_null() && !elements.is_null(),
            dispatch: core && !load("glDispatchComputeIndirect").is_null(),
        };
        Self {
            arrays: capabilities
                .multi_draw
                .then(|| unsafe { std::mem::transmute::<*const c_void, Arrays>(arrays) }),
            elements: capabilities
                .multi_draw
                .then(|| unsafe { std::mem::transmute::<*const c_void, Elements>(elements) }),
            capabilities,
        }
    }
    pub(crate) fn draw(
        &self,
        gl: &glow::Context,
        indexed: bool,
        offset: i32,
        count: i32,
    ) -> EngineResult<()> {
        let pointer = offset as usize as *const c_void;
        let unsupported = EngineError::UnsupportedGraphicsFeature {
            feature: "Multi-draw indirect",
        };
        unsafe {
            match (indexed, count) {
                (false, 1) => gl.draw_arrays_indirect_offset(glow::TRIANGLES, offset),
                (true, 1) => {
                    gl.draw_elements_indirect_offset(glow::TRIANGLES, glow::UNSIGNED_INT, offset)
                }
                (false, _) => self.arrays.ok_or(unsupported)?(glow::TRIANGLES, pointer, count, 0),
                (true, _) => self.elements.ok_or(unsupported)?(
                    glow::TRIANGLES,
                    glow::UNSIGNED_INT,
                    pointer,
                    count,
                    0,
                ),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_procedures_disable_submission() {
        let functions = IndirectFunctions::load(OpenGlVersion::V4_3, |_| std::ptr::null());
        assert!(!functions.capabilities.draw);
        assert!(!functions.capabilities.dispatch);
        assert!(!functions.capabilities.multi_draw);
    }
}
