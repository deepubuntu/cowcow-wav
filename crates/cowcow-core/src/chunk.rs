use anyhow::Result;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::hash::hash_to_chunk_path;
use crate::journal::{append_event, new_event};
use crate::manifest;
use crate::project::Project;
use crate::sample::{ChunkDescriptor, Sample};
use crate::time::now_rfc3339;
use serde_json::json;

pub trait Chunker {
    fn chunk_file(&self, project: &Project, sample: &Sample) -> Result<Vec<ChunkDescriptor>>;
}

#[derive(Debug, Clone)]
pub struct FixedChunker {
    pub chunk_size_bytes: usize,
}

impl Chunker for FixedChunker {
    fn chunk_file(&self, project: &Project, sample: &Sample) -> Result<Vec<ChunkDescriptor>> {
        chunk_sample(project, sample, self.chunk_size_bytes)
    }
}

pub fn parse_chunk_size(value: &str) -> Result<usize> {
    let lower = value.trim().to_ascii_lowercase();
    let number = lower
        .trim_end_matches("mb")
        .trim_end_matches('m')
        .trim_end_matches("kb")
        .trim_end_matches('k')
        .trim_end_matches("gb")
        .trim_end_matches('g');
    let n: usize = number.parse()?;
    if lower.ends_with("gb") || lower.ends_with('g') {
        Ok(n * 1024 * 1024 * 1024)
    } else if lower.ends_with("kb") || lower.ends_with('k') {
        Ok(n * 1024)
    } else {
        Ok(n * 1024 * 1024)
    }
}

pub fn chunk_sample(
    project: &Project,
    sample: &Sample,
    chunk_size: usize,
) -> Result<Vec<ChunkDescriptor>> {
    let mut file = File::open(&sample.source_path)?;
    let mut offset = 0_u64;
    let mut chunks = Vec::new();
    loop {
        let mut buf = vec![0_u8; chunk_size];
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        buf.truncate(read);
        let hash = format!("blake3:{}", blake3::hash(&buf).to_hex());
        let dest = hash_to_chunk_path(&project.chunks_dir(), &hash);
        if !dest.exists() {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&dest, &buf)?;
        }
        chunks.push(ChunkDescriptor {
            chunk_id: hash.clone(),
            sample_id: sample.sample_id.clone(),
            offset,
            size_bytes: read as u64,
            hash,
            compression: "none".to_string(),
            local_path: path_relative_to(&project.root, &dest),
            created_at: now_rfc3339(),
        });
        offset += read as u64;
    }
    Ok(chunks)
}

pub fn chunk_all(project: &Project, chunk_size: usize) -> Result<Vec<ChunkDescriptor>> {
    let samples = manifest::read_samples(project)?;
    if samples.is_empty() {
        anyhow::bail!("no samples found; run ingest before chunk");
    }
    let mut existing = manifest::read_chunks(project)?;
    let mut seen: HashSet<(String, u64)> = existing
        .iter()
        .map(|chunk| (chunk.sample_id.clone(), chunk.offset))
        .collect();
    for sample in &samples {
        for chunk in chunk_sample(project, sample, chunk_size)? {
            if seen.insert((chunk.sample_id.clone(), chunk.offset)) {
                existing.push(chunk);
            }
        }
    }
    manifest::write_chunks(project, &existing)?;
    append_event(
        project,
        &new_event(
            &project.config.project.name,
            None,
            "chunking_completed",
            json!({ "chunk_count": existing.len(), "chunk_size_bytes": chunk_size }),
        ),
    )?;
    Ok(existing)
}

pub fn path_relative_to(root: &Path, path: &Path) -> std::path::PathBuf {
    path.strip_prefix(root).unwrap_or(path).to_path_buf()
}
