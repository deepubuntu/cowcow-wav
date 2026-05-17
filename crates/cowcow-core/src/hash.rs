use anyhow::Result;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

pub trait Hasher {
    fn hash_file(&self, path: &Path) -> Result<String>;
    fn hash_bytes(&self, bytes: &[u8]) -> String;
}

#[derive(Debug, Clone, Default)]
pub struct Blake3Hasher;

impl Hasher for Blake3Hasher {
    fn hash_file(&self, path: &Path) -> Result<String> {
        hash_file(path)
    }

    fn hash_bytes(&self, bytes: &[u8]) -> String {
        format!("blake3:{}", blake3::hash(bytes).to_hex())
    }
}

pub fn hash_file(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0_u8; 1024 * 1024];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(format!("blake3:{}", hasher.finalize().to_hex()))
}

pub fn hash_and_copy_bytes(bytes: &[u8], dest: &Path) -> Result<String> {
    let hash = format!("blake3:{}", blake3::hash(bytes).to_hex());
    if !dest.exists() {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = File::create(dest)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    Ok(hash)
}

pub fn hash_to_chunk_path(chunks_dir: &Path, hash: &str) -> std::path::PathBuf {
    let digest = hash.strip_prefix("blake3:").unwrap_or(hash);
    let a = &digest[0..2];
    let b = &digest[2..4];
    chunks_dir.join(a).join(b).join(digest)
}
