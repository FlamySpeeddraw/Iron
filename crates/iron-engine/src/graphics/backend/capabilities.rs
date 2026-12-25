#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SceneTargetSupport {
    pub hdr: bool,
    pub geometry: bool,
    pub history: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphicsCapabilities {
    pub extent: [u32; 2],
    pub targets: SceneTargetSupport,
    pub max_storage_bytes: u64,
    pub max_texture_size: u32,
    pub max_compute_groups: [u32; 3],
    pub max_tessellation_level: Option<u32>,
    pub indexed_indirect: bool,
    pub bc_compression: bool,
    pub gpu_timestamps: bool,
    pub pixel_readback: bool,
    pub debug_markers: bool,
    pub gpu_capture: bool,
}
