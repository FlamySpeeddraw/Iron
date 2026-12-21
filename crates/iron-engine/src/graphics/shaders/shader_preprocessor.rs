use super::{ShaderLanguage, ShaderVariant};
use crate::{EngineError, EngineResult};
use std::{
    borrow::Cow,
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

const MAX_DEPTH: usize = 64;
const MAX_BYTES: usize = 16 * 1024 * 1024;

impl ShaderVariant {
    pub fn preprocess<'a>(&self, source: &'a str) -> EngineResult<Cow<'a, str>> {
        self.check_language()?;
        let source = source.trim_start_matches('\u{feff}');
        if self.definitions.is_empty()
            && !source.contains("include")
            && !source.contains("#pragma once")
        {
            return Ok(Cow::Borrowed(source));
        }
        Processor::new(self).run(source, None).map(Cow::Owned)
    }

    pub fn preprocess_file(&self, path: impl AsRef<Path>) -> EngineResult<String> {
        self.check_language()?;
        let path = canonical(path.as_ref())?;
        let text = read(&path)?;
        Processor::new(self).run(&text, Some(path))
    }

    fn check_language(&self) -> EngineResult<()> {
        match self.language {
            ShaderLanguage::Glsl => Ok(()),
            other => Err(EngineError::UnsupportedShaderLanguage(other)),
        }
    }
}

fn canonical(path: &Path) -> EngineResult<PathBuf> {
    path.canonicalize()
        .map_err(|source| EngineError::ShaderFileRead {
            path: path.to_owned(),
            source,
        })
}

fn read(path: &Path) -> EngineResult<String> {
    fs::read_to_string(path).map_err(|source| EngineError::ShaderFileRead {
        path: path.to_owned(),
        source,
    })
}

struct Processor<'a> {
    variant: &'a ShaderVariant,
    stack: Vec<PathBuf>,
    guards: HashMap<PathBuf, usize>,
    output: String,
}

impl<'a> Processor<'a> {
    fn new(variant: &'a ShaderVariant) -> Self {
        Self {
            variant,
            stack: Vec::new(),
            guards: HashMap::new(),
            output: String::new(),
        }
    }

    fn run(mut self, text: &str, path: Option<PathBuf>) -> EngineResult<String> {
        if let Some(path) = path {
            self.stack.push(path);
        }
        self.expand(text, true)?;
        Ok(self.output)
    }

    fn resolve(&self, name: &str, local: bool) -> EngineResult<PathBuf> {
        let parent = self
            .stack
            .last()
            .and_then(|path| path.parent())
            .filter(|_| local);
        for dir in parent
            .into_iter()
            .chain(self.variant.include_dirs.iter().map(PathBuf::as_path))
        {
            let path = dir.join(name);
            if path.is_file() {
                return canonical(&path);
            }
        }
        Err(EngineError::ShaderPreprocessing(format!(
            "Include {name:?} not found from {:?}",
            self.stack.last()
        )))
    }

    fn include(&mut self, argument: &str) -> EngineResult<()> {
        let (name, local) = if let Some(name) =
            argument.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
        {
            (name, true)
        } else if let Some(name) = argument.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
            (name, false)
        } else {
            return Err(EngineError::ShaderPreprocessing(format!(
                "Invalid include {argument:?}"
            )));
        };
        if name.is_empty() || name.contains(['"', '<', '>']) {
            return Err(EngineError::ShaderPreprocessing(format!(
                "Invalid include {argument:?}"
            )));
        }
        let path = self.resolve(name, local)?;
        if self.stack.contains(&path) {
            if self.guards.contains_key(&path) {
                return Ok(());
            }
            return Err(EngineError::ShaderPreprocessing(format!(
                "Include cycle {:?} -> {}",
                self.stack,
                path.display()
            )));
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err(EngineError::ShaderPreprocessing(
                "Include depth exceeded".into(),
            ));
        }
        let text = read(&path)?;
        self.stack.push(path);
        self.output.push_str("#line 1\n");
        let result = self.expand(&text, false);
        self.stack.pop();
        result
    }

    fn expand(&mut self, text: &str, root: bool) -> EngineResult<()> {
        let mut block = false;
        let mut inject = root && !self.variant.definitions.is_empty();
        let mut guarded = false;
        let mut conditional = 0usize;
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let clean = without_comments(line, &mut block);
            let code = clean.trim();
            let directive = code.strip_prefix('#').unwrap_or("").trim_start();
            let split = directive
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(directive.len());
            let (keyword, rest) = directive.split_at(split);
            let argument = rest.trim();
            if keyword == "version" && !root {
                return Err(EngineError::ShaderPreprocessing(format!(
                    "Unexpected #version in {:?}",
                    self.stack.last()
                )));
            }
            if inject && !code.is_empty() {
                inject = false;
                if keyword == "version" {
                    self.output.push_str(&clean);
                    self.output.push('\n');
                }
                for (name, value) in &self.variant.definitions {
                    self.output.push_str(&format!("#define {name} {value}\n"));
                }
                self.output.push_str(&format!(
                    "#line {}\n",
                    index + 1 + usize::from(keyword == "version")
                ));
                if keyword == "version" {
                    continue;
                }
            }
            match keyword {
                "include" => {
                    let offset = self.output.len();
                    if let Err(error) = self.include(argument) {
                        if conditional == 0 {
                            return Err(error);
                        }
                        self.output.truncate(offset);
                        self.output.push_str(&format!(
                            "#error Invalid include at line {}: {argument}\n",
                            index + 1
                        ));
                    }
                    self.output.push_str(&format!("#line {}\n", index + 2));
                }
                "pragma" if argument == "once" => {
                    if !root && !guarded {
                        let id = self.guards.len();
                        let guard = self
                            .guards
                            .entry(self.stack.last().unwrap().clone())
                            .or_insert(id);
                        self.output.push_str(&format!(
                            "#ifndef IRON_INCLUDE_{guard}\n#define IRON_INCLUDE_{guard}\n"
                        ));
                        guarded = true;
                    } else {
                        self.output.push('\n');
                    }
                }
                _ => {
                    match keyword {
                        "if" | "ifdef" | "ifndef" => conditional += 1,
                        "endif" => conditional = conditional.saturating_sub(1),
                        _ => {}
                    }
                    self.output.push_str(&clean);
                    self.output.push('\n');
                }
            }
            if self.output.len() > MAX_BYTES {
                return Err(EngineError::ShaderPreprocessing(
                    "Expanded shader exceeds 16 MiB".into(),
                ));
            }
        }
        if guarded {
            self.output.push_str("#endif\n");
        }
        Ok(())
    }
}

fn without_comments<'a>(line: &'a str, block: &mut bool) -> Cow<'a, str> {
    if !*block && !line.contains("/*") && !line.contains("//") {
        return Cow::Borrowed(line);
    }
    let mut result = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        if *block {
            if c == '*' && chars.next_if_eq(&'/').is_some() {
                *block = false;
            }
        } else if !quoted && c == '/' && chars.next_if_eq(&'/').is_some() {
            break;
        } else if !quoted && c == '/' && chars.next_if_eq(&'*').is_some() {
            result.push(' ');
            *block = true;
        } else {
            if c == '"' {
                quoted = !quoted;
            }
            result.push(c);
        }
    }
    Cow::Owned(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_precedes_canonical_definitions() {
        let mut variant = ShaderVariant::default();
        variant.define("Z", 2).unwrap().define("A", 1).unwrap();
        let source = variant
            .preprocess(
                "\u{feff}/* header\n#include \"ignored\"\n*/\n#version 430 core\n#if A\n#endif",
            )
            .unwrap();
        assert!(
            source
                .trim_start()
                .starts_with("#version 430 core\n#define A 1\n#define Z 2\n#line 5\n#if A")
        );
        assert!(!source.contains("ignored"));
    }

    #[test]
    fn inserts_before_unversioned_code() {
        let mut variant = ShaderVariant::default();
        variant.define("FEATURE", "").unwrap();
        assert!(
            variant
                .preprocess("void main() {}")
                .unwrap()
                .starts_with("#define FEATURE \n#line 1\nvoid")
        );
    }

    #[test]
    fn rejects_invalid_definitions_and_languages() {
        let mut variant = ShaderVariant::default();
        for name in ["", "9BAD", "A B", "GL_TEST", "X__Y"] {
            assert!(variant.define(name, 1).is_err());
        }
        for value in ["1\n#define X 1", "/*", "\\", "#", "//"] {
            assert!(variant.define("KEY", value).is_err());
        }
        for language in [ShaderLanguage::Hlsl, ShaderLanguage::Wgsl] {
            assert!(matches!(
                ShaderVariant::new(language).preprocess(""),
                Err(EngineError::UnsupportedShaderLanguage(_))
            ));
        }
    }

    #[test]
    fn canonical_paths_detect_cycles_and_nested_changes() {
        let dir = std::env::temp_dir().join(format!(
            "iron-includes-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let root = dir.join("main.glsl");
        let nested = dir.join("nested.glsl");
        let leaf = dir.join("leaf.glsl");
        fs::write(
            &root,
            "#version 430 core\n#include <nested.glsl>\nvoid main(){}",
        )
        .unwrap();
        fs::write(&nested, "# include \"./leaf.glsl\" // local").unwrap();
        fs::write(&leaf, "const int N=1;").unwrap();
        let mut variant = ShaderVariant::default();
        variant.include_dir(&dir);
        variant.define("QUALITY", 2).unwrap();
        let before = variant.preprocess_file(&root).unwrap();
        assert!(before.contains("const int N=1;"));
        assert!(before.contains("#line 3\nvoid main()"));
        fs::write(&leaf, "const int N=2;").unwrap();
        let after = variant.preprocess_file(&root).unwrap();
        assert_ne!(before, after);
        assert!(after.contains("#define QUALITY 2"));
        fs::write(&leaf, "#include \"./nested.glsl\"").unwrap();
        assert!(
            variant
                .preprocess_file(&root)
                .unwrap_err()
                .to_string()
                .contains("cycle")
        );
        fs::write(&leaf, "#version 430 core").unwrap();
        assert!(variant.preprocess_file(&root).is_err());
        for path in [root, nested, leaf] {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn rejects_missing_or_malformed_includes_and_defers_conditional_errors() {
        let variant = ShaderVariant::default();
        assert!(variant.preprocess("#include \"missing\"").is_err());
        assert!(variant.preprocess("#include broken").is_err());
        let text = variant
            .preprocess("#if 0\n#include \"missing\"\n#endif")
            .unwrap();
        assert!(text.contains("#if 0\n#error"));
    }

    #[test]
    fn default_inline_source_is_borrowed() {
        assert!(matches!(
            ShaderVariant::default().preprocess("void main() {}"),
            Ok(Cow::Borrowed(_))
        ));
    }
}
