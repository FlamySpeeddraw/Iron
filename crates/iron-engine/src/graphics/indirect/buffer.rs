use super::IndirectCommand;
use crate::{EngineError, EngineResult, ShaderStorageBufferId};
#[derive(Clone, Copy, Debug)]
pub struct IndirectBuffer<C: IndirectCommand> {
    pub(crate) storage: ShaderStorageBufferId,
    pub(crate) target: C::Target,
    pub(crate) count: usize,
    pub(crate) capacity: u32,
}
impl<C: IndirectCommand> IndirectBuffer<C> {
    pub fn command_count(&self) -> usize {
        self.count
    }
    pub fn target(&self) -> C::Target {
        self.target
    }
    pub(crate) fn offset(&self, first: usize, count: usize) -> EngineResult<i32> {
        offset(self.count, first, count, size_of::<C>())
    }
    pub(crate) fn bytes(commands: &[C]) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(commands.as_ptr().cast(), std::mem::size_of_val(commands))
        }
    }
}
fn offset(total: usize, first: usize, count: usize, stride: usize) -> EngineResult<i32> {
    if count == 0 || first >= total || count > total - first || total > i32::MAX as usize / stride {
        return Err(EngineError::InvalidGraphicsResource);
    }
    Ok((first * stride) as i32)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_command_span_before_multiplication() {
        assert_eq!(offset(3, 1, 2, 20).unwrap(), 20);
        for (first, count) in [(0, 0), (2, 2), (usize::MAX, 1), (1, usize::MAX)] {
            assert!(offset(3, first, count, 20).is_err());
        }
        assert!(offset(usize::MAX, 0, 1, 20).is_err());
    }
}
