#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(i32)]
pub enum ToneMapping {
    None = 0,
    Reinhard = 1,
    Exponential = 2,
    #[default]
    Aces = 3,
    Uncharted2 = 4,
}

impl ToneMapping {
    pub const COUNT: usize = 5;

    pub const ALL: [Self; Self::COUNT] = [
        Self::None,
        Self::Reinhard,
        Self::Exponential,
        Self::Aces,
        Self::Uncharted2,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Reinhard => "Reinhard",
            Self::Exponential => "Exponential",
            Self::Aces => "ACES",
            Self::Uncharted2 => "Uncharted 2",
        }
    }

    pub const fn shader_value(self) -> i32 {
        self as i32
    }

    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Reinhard,
            Self::Reinhard => Self::Exponential,
            Self::Exponential => Self::Aces,
            Self::Aces => Self::Uncharted2,
            Self::Uncharted2 => Self::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_operator() {
        assert_eq!(ToneMapping::default(), ToneMapping::Aces);
    }

    #[test]
    fn shader_values() {
        for (index, operator) in ToneMapping::ALL.into_iter().enumerate() {
            assert_eq!(operator.shader_value(), index as i32);
        }
    }

    #[test]
    fn operator_cycle() {
        let mut operator = ToneMapping::None;

        for _ in 0..ToneMapping::COUNT {
            operator = operator.next();
        }

        assert_eq!(operator, ToneMapping::None);
    }
}
