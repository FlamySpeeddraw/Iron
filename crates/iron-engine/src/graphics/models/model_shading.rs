#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ModelShading {
    #[default]
    BlinnPhong,
    Pbr,
}
