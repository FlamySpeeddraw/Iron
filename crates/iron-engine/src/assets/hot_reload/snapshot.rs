use super::error;
use crate::EngineResult;
use std::{
    fs::File,
    hash::{DefaultHasher, Hasher},
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, PartialEq)]
pub(super) struct Snapshot(Arc<[(PathBuf, u64)]>);

fn fingerprint(path: &Path) -> EngineResult<u64> {
    let mut file = File::open(path).map_err(|e| error(format!("{}: {e}", path.display())))?;
    let mut hash = DefaultHasher::new();
    let mut buffer = [0; 16384];
    loop {
        let n = file.read(&mut buffer).map_err(error)?;
        if n == 0 {
            break;
        }
        hash.write(&buffer[..n]);
    }
    Ok(hash.finish())
}

impl Snapshot {
    pub fn read<'a>(
        root: &'a Path,
        dependencies: impl Iterator<Item = &'a Path>,
    ) -> EngineResult<Self> {
        let files = std::iter::once(root)
            .chain(dependencies)
            .map(|p| Ok((p.to_owned(), fingerprint(p)?)))
            .collect::<EngineResult<Vec<_>>>()?;
        Ok(Self(files.into()))
    }
    pub fn root(&self) -> &Path {
        &self.0[0].0
    }
    pub fn same_paths(&self, other: &Self) -> bool {
        self.0.iter().map(|p| &p.0).eq(other.0.iter().map(|p| &p.0))
    }
    pub fn changed(&self) -> EngineResult<Option<Self>> {
        let mut next = None;
        for (index, (file, hash)) in self.0.iter().enumerate() {
            let actual = match fingerprint(file) {
                Ok(hash) => hash,
                Err(_) if index > 0 && next.is_some() => {
                    return Self::read(self.root(), std::iter::empty()).map(Some);
                }
                Err(e) => return Err(e),
            };
            if actual != *hash {
                let files = next.get_or_insert_with(|| self.0.to_vec());
                files[index].1 = actual;
            }
        }
        Ok(next.map(|files| Self(files.into())))
    }
}
