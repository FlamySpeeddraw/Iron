use super::{ShaderLanguage, ShaderVariant};
use crate::{EngineError, EngineResult};
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

impl ShaderVariant {
    pub fn preprocess_file(&self, path: impl AsRef<Path>) -> EngineResult<String> {
        let path = path.as_ref();
        let text = read(path)?;
        self.expand(
            &text,
            &mut vec![
                path.canonicalize()
                    .map_err(|e| EngineError(e.to_string()))?,
            ],
        )
    }
    pub fn preprocess<'a>(&self, source: &'a str) -> EngineResult<Cow<'a, str>> {
        if self.language == ShaderLanguage::Wgsl
            && self.definitions.is_empty()
            && !source.contains("#include")
        {
            return Ok(Cow::Borrowed(source));
        }
        self.expand(source, &mut Vec::new()).map(Cow::Owned)
    }
    fn expand(&self, text: &str, stack: &mut Vec<PathBuf>) -> EngineResult<String> {
        if self.language != ShaderLanguage::Wgsl {
            return Err(EngineError("Expected WGSL shader source".into()));
        }
        let mut output = String::new();
        for (key, value) in &self.definitions {
            output.push_str(&format!("const {key} = {value};\n"));
        }
        self.includes(text, stack, &mut output)?;
        Ok(output)
    }
    fn includes(
        &self,
        text: &str,
        stack: &mut Vec<PathBuf>,
        output: &mut String,
    ) -> EngineResult<()> {
        for line in text.lines() {
            let Some(arg) = line.trim().strip_prefix("#include") else {
                output.push_str(line);
                output.push('\n');
                continue;
            };
            let name = arg
                .trim()
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| EngineError(format!("Invalid include {line}")))?;
            let path = stack
                .last()
                .and_then(|p| p.parent())
                .into_iter()
                .chain(self.include_dirs.iter().map(PathBuf::as_path))
                .find_map(|dir| dir.join(name).canonicalize().ok())
                .ok_or_else(|| EngineError(format!("Missing include {name}")))?;
            if stack.contains(&path) || stack.len() >= 64 {
                return Err(EngineError(format!(
                    "Cyclic or too deeply nested include {name}"
                )));
            }
            let source = read(&path)?;
            stack.push(path);
            self.includes(&source, stack, output)?;
            stack.pop();
        }
        Ok(())
    }
}
fn read(path: &Path) -> EngineResult<String> {
    std::fs::read_to_string(path).map_err(|e| EngineError(format!("{}: {e}", path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wgsl_definitions() {
        let mut v = ShaderVariant::default();
        v.define("LIGHT_COUNT", "3u").unwrap();
        assert!(
            v.preprocess("fn f(){}")
                .unwrap()
                .starts_with("const LIGHT_COUNT = 3u;")
        );
        assert!(v.preprocess("#include \"missing\"").is_err());
        assert!(
            ShaderVariant::new(ShaderLanguage::Glsl)
                .preprocess("")
                .is_err()
        );
    }
}
