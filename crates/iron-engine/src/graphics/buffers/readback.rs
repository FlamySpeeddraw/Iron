use crate::{EngineError, EngineResult};
use glow::HasContext;

pub(super) fn read(
    gl: &glow::Context,
    buffer: glow::NativeBuffer,
    offset: usize,
    data: &mut [u8],
) -> EngineResult<()> {
    if data.is_empty() {
        return Ok(());
    }
    let offset = i32::try_from(offset).map_err(|_| EngineError::InvalidGraphicsResource)?;
    unsafe {
        let previous = gl.get_parameter_buffer(glow::COPY_READ_BUFFER_BINDING);
        gl.bind_buffer(glow::COPY_READ_BUFFER, Some(buffer));
        let error = gl.get_error();
        if error != glow::NO_ERROR {
            gl.bind_buffer(glow::COPY_READ_BUFFER, previous);
            return Err(EngineError::OpenGlError(error));
        }
        gl.get_buffer_sub_data(glow::COPY_READ_BUFFER, offset, data);
        gl.bind_buffer(glow::COPY_READ_BUFFER, previous);
        let error = gl.get_error();
        if error != glow::NO_ERROR {
            return Err(EngineError::OpenGlError(error));
        }
    }
    Ok(())
}
