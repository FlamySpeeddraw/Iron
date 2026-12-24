use crate::{ResourceStatistics, TextureId};
use std::fmt::{self, Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceStatus {
    Active,
    Retained,
    Deferred,
    Uploading,
}

#[derive(Debug)]
pub struct DeviceResource {
    pub name: String,
    pub status: ResourceStatus,
    pub program_generation: Option<u64>,
    pub estimated_bytes: Option<u64>,
    pub initialized: Option<bool>,
    pub sampled_texture: Option<TextureId>,
}

#[derive(Debug)]
pub struct ResourceInventory {
    pub statistics: ResourceStatistics,
    pub entries: Vec<DeviceResource>,
}

impl Display for ResourceInventory {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "Device estimates | {:?}", self.statistics)?;
        for item in &self.entries {
            write!(f, "{:?} ", item.status)?;
            if let Some(g) = item.program_generation {
                write!(f, "program {g} / ")?;
            }
            write!(f, "{}", item.name)?;
            if let Some(n) = item.estimated_bytes {
                write!(f, " | {n} B")?;
            } else {
                write!(f, " | unmeasured")?;
            }
            if let Some(ready) = item.initialized {
                write!(f, " | initialized={ready}")?;
            }
            if let Some(id) = item.sampled_texture {
                write!(f, " | samples {id:?}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
