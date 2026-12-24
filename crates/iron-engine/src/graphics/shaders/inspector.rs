use crate::backend::ShaderSlot;
use std::fmt::{self, Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderMember {
    pub name: String,
    pub ty: String,
    pub offset: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderBinding {
    pub used: bool,
    pub group: u32,
    pub binding: u32,
    pub name: String,
    pub space: String,
    pub ty: String,
    pub size: Option<u32>,
    pub members: Vec<ShaderMember>,
}

#[derive(Debug)]
pub struct ShaderInspection {
    pub stage: String,
    pub slot: Option<ShaderSlot>,
    pub entry: String,
    pub workgroup: Option<[u32; 3]>,
    pub source_bytes: usize,
    pub spirv_bytes: Option<usize>,
    pub source_crc32: u32,
    pub bindings: Option<Vec<ShaderBinding>>,
    pub definitions: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Default)]
pub struct ShaderReload {
    pub successes: u64,
    pub failures: u64,
    pub slot: Option<ShaderSlot>,
    pub last_error: Option<String>,
}

#[derive(Debug)]
pub struct ShaderGroup<'a> {
    pub name: &'static str,
    pub generation: Option<u64>,
    pub variant: String,
    pub shaders: &'a [ShaderInspection],
}

#[derive(Debug)]
pub struct ShaderInventory<'a> {
    pub groups: Vec<ShaderGroup<'a>>,
    pub cache_hits: u64,
    pub last_compile_error: Option<&'a str>,
    pub reload: &'a ShaderReload,
}

impl Display for ShaderInventory<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Cache hits: {} | reloads: {} successful, {} failed",
            self.cache_hits, self.reload.successes, self.reload.failures
        )?;
        if let Some(slot) = self.reload.slot {
            writeln!(f, "Last reload: {slot:?}")?;
        } else if self.reload.successes > 0 || self.reload.failures > 0 {
            writeln!(f, "Last reload: program")?;
        }
        if let Some(error) = &self.reload.last_error {
            writeln!(f, "Reload error: {error}")?;
        }
        if let Some(error) = self.last_compile_error {
            writeln!(f, "Last recorded pipeline error (historical): {error}")?;
        }
        for (index, group) in self.groups.iter().enumerate() {
            write!(f, "\nVariant {index} / {}", group.name)?;
            if let Some(g) = group.generation {
                write!(f, " / program {g}")?;
            }
            writeln!(f, " / {}", group.variant)?;
            for s in group.shaders {
                write!(f, "  {} {}", s.stage, s.entry)?;
                if let Some(slot) = s.slot {
                    write!(f, " | slot={slot:?}")?;
                }
                write!(
                    f,
                    " | source {} B CRC32 {:08x}",
                    s.source_bytes, s.source_crc32
                )?;
                if let Some(bytes) = s.spirv_bytes {
                    write!(f, " | SPIR-V {bytes} B")?;
                }
                if let Some(size) = s.workgroup {
                    write!(f, " | workgroup {size:?}")?;
                }
                writeln!(f)?;
                let Some(bindings) = &s.bindings else {
                    writeln!(f, "    Reflection unavailable")?;
                    continue;
                };
                for b in bindings {
                    write!(
                        f,
                        "    {}:{} {} {} {}",
                        b.group, b.binding, b.name, b.space, b.ty
                    )?;
                    if !b.used {
                        write!(f, " (unused)")?;
                    }
                    if let Some(size) = b.size {
                        write!(f, " {size} B")?;
                    }
                    writeln!(f)?;
                    for m in &b.members {
                        writeln!(f, "      +{} {} {}", m.offset, m.name, m.ty)?;
                    }
                }
            }
        }
        Ok(())
    }
}
