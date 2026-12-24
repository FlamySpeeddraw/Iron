use std::{
    fs::File,
    hash::{DefaultHasher, Hasher},
    io::Read,
    path::Path,
};

pub(super) fn fingerprint(path: &Path) -> std::io::Result<u64> {
    let mut file = File::open(path)?;
    let mut hash = DefaultHasher::new();
    let mut buffer = [0; 16384];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.write(&buffer[..n]);
    }
    Ok(hash.finish())
}

pub(super) fn fingerprint_bytes(data: &[u8]) -> u64 {
    let mut hash = DefaultHasher::new();
    for chunk in data.chunks(16384) {
        hash.write(chunk);
    }
    hash.finish()
}
