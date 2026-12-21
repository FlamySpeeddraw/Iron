use crate::{EngineError, EngineResult};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShaderLanguage {
    #[default]
    Glsl,
    Hlsl,
    Wgsl,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct ShaderVariant {
    pub language: ShaderLanguage,
    pub(super) definitions: BTreeMap<String, String>,
    pub(super) include_dirs: Vec<PathBuf>,
}

impl ShaderVariant {
    pub fn new(language: ShaderLanguage) -> Self {
        Self {
            language,
            ..Default::default()
        }
    }

    pub fn define(&mut self, name: &str, value: impl ToString) -> EngineResult<&mut Self> {
        let value = value.to_string();
        Self::validate(name, &value)?;
        self.definitions.insert(name.to_owned(), value);
        Ok(self)
    }

    pub fn definition(&self, name: &str) -> Option<&str> {
        self.definitions.get(name).map(String::as_str)
    }

    pub fn include_dir(&mut self, path: impl Into<PathBuf>) -> &mut Self {
        self.include_dirs.push(path.into());
        self
    }

    pub(super) fn validate(name: &str, value: &str) -> EngineResult<()> {
        if name.is_empty()
            || name.starts_with("GL_")
            || name.contains("__")
            || name.as_bytes()[0].is_ascii_digit()
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || value.contains(['\n', '\r', '\0', '#', '\\'])
            || value.contains("/*")
            || value.contains("//")
        {
            return Err(EngineError::ShaderPreprocessing(format!(
                "Invalid shader definition {name:?}"
            )));
        }
        Ok(())
    }
}
