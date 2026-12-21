#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderAccessMode {
    Read,
    Write,
    ReadWrite,
}

impl RenderAccessMode {
    pub const fn is_read(self) -> bool {
        matches!(self, Self::Read | Self::ReadWrite)
    }

    pub const fn is_write(self) -> bool {
        matches!(self, Self::Write | Self::ReadWrite)
    }

    pub const fn is_read_only(self) -> bool {
        matches!(self, Self::Read)
    }

    pub const fn is_write_only(self) -> bool {
        matches!(self, Self::Write)
    }

    pub const fn is_read_write(self) -> bool {
        matches!(self, Self::ReadWrite)
    }

    pub const fn conflicts_with(self, other: Self) -> bool {
        self.is_write() || other.is_write()
    }

    pub const fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::Read, Self::Read) => Self::Read,
            (Self::Write, Self::Write) => Self::Write,
            _ => Self::ReadWrite,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_access() {
        let mode = RenderAccessMode::Read;

        assert!(mode.is_read());
        assert!(!mode.is_write());
        assert!(mode.is_read_only());
        assert!(!mode.is_write_only());
        assert!(!mode.is_read_write());
    }

    #[test]
    fn write_access() {
        let mode = RenderAccessMode::Write;

        assert!(!mode.is_read());
        assert!(mode.is_write());
        assert!(!mode.is_read_only());
        assert!(mode.is_write_only());
        assert!(!mode.is_read_write());
    }

    #[test]
    fn read_write_access() {
        let mode = RenderAccessMode::ReadWrite;

        assert!(mode.is_read());
        assert!(mode.is_write());
        assert!(!mode.is_read_only());
        assert!(!mode.is_write_only());
        assert!(mode.is_read_write());
    }

    #[test]
    fn access_conflicts() {
        let modes = [
            RenderAccessMode::Read,
            RenderAccessMode::Write,
            RenderAccessMode::ReadWrite,
        ];

        for first in modes {
            for second in modes {
                let expected = first != RenderAccessMode::Read || second != RenderAccessMode::Read;

                assert_eq!(first.conflicts_with(second), expected,);
            }
        }
    }

    #[test]
    fn merge_access_modes() {
        use RenderAccessMode::*;

        assert_eq!(Read.merge(Read), Read);
        assert_eq!(Write.merge(Write), Write);
        assert_eq!(Read.merge(Write), ReadWrite);
        assert_eq!(Write.merge(Read), ReadWrite);
        assert_eq!(Read.merge(ReadWrite), ReadWrite);
        assert_eq!(Write.merge(ReadWrite), ReadWrite);
        assert_eq!(ReadWrite.merge(Read), ReadWrite);
        assert_eq!(ReadWrite.merge(Write), ReadWrite);
        assert_eq!(ReadWrite.merge(ReadWrite), ReadWrite);
    }
}
