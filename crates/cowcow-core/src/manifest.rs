use anyhow::Result;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use crate::project::Project;
use crate::sample::{ChunkDescriptor, PriorityResult, QcResult, Sample};

pub fn append_jsonl<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{}", serde_json::to_string(value)?)?;
    Ok(())
}

pub fn write_jsonl<T: Serialize>(path: &Path, values: &[T]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, "")?;
    for value in values {
        append_jsonl(path, value)?;
    }
    Ok(())
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(value)?)?;
    Ok(())
}

pub fn read_jsonl<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = fs::File::open(path)?;
    let reader = BufReader::new(file);
    let mut values = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        values.push(serde_json::from_str(&line)?);
    }
    Ok(values)
}

pub fn samples_path(project: &Project) -> std::path::PathBuf {
    project.manifests_dir().join("samples.jsonl")
}

pub fn chunks_path(project: &Project) -> std::path::PathBuf {
    project.manifests_dir().join("chunks.jsonl")
}

pub fn qc_path(project: &Project) -> std::path::PathBuf {
    project.root.join("qc").join("qc_results.jsonl")
}

pub fn priority_path(project: &Project) -> std::path::PathBuf {
    project.queue_dir().join("priority.jsonl")
}

pub fn sync_state_path(project: &Project) -> std::path::PathBuf {
    project.queue_dir().join("sync_state.jsonl")
}

pub fn read_samples(project: &Project) -> Result<Vec<Sample>> {
    read_jsonl(&samples_path(project))
}

pub fn write_samples(project: &Project, samples: &[Sample]) -> Result<()> {
    let path = samples_path(project);
    fs::write(&path, "")?;
    for sample in samples {
        append_jsonl(&path, sample)?;
    }
    Ok(())
}

pub fn read_chunks(project: &Project) -> Result<Vec<ChunkDescriptor>> {
    read_jsonl(&chunks_path(project))
}

pub fn write_chunks(project: &Project, chunks: &[ChunkDescriptor]) -> Result<()> {
    let path = chunks_path(project);
    fs::write(&path, "")?;
    for chunk in chunks {
        append_jsonl(&path, chunk)?;
    }
    Ok(())
}

pub fn read_qc_map(project: &Project) -> Result<HashMap<String, QcResult>> {
    Ok(read_jsonl::<QcResult>(&qc_path(project))?
        .into_iter()
        .map(|result| (result.sample_id.clone(), result))
        .collect())
}

pub fn read_priority_map(project: &Project) -> Result<HashMap<String, PriorityResult>> {
    Ok(read_jsonl::<PriorityResult>(&priority_path(project))?
        .into_iter()
        .map(|result| (result.sample_id.clone(), result))
        .collect())
}
