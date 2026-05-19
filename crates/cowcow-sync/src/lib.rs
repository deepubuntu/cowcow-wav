pub mod bandwidth;
pub mod filesystem;
pub mod local_queue;
pub mod object_store;
pub mod resume;
pub mod retry;
pub mod s3;

use anyhow::Result;
use cowcow_core::hash::{hash_file, hash_to_chunk_path};
use cowcow_core::journal::{append_event, new_event};
use cowcow_core::manifest;
use cowcow_core::{ChunkDescriptor, Project, Sample, SyncClass};
use cowcow_policy::sync_policy::priority_rank;
use cowcow_policy::{policy::parse_sync_class, Policy};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SyncOptions {
    pub classes: Vec<SyncClass>,
    pub resume: bool,
    pub fail_after_chunks: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncState {
    pub sample_id: String,
    pub chunk_id: String,
    pub destination: String,
    pub verified: bool,
    pub uploaded_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncSummary {
    pub uploaded_chunks: usize,
    pub skipped_chunks: usize,
    pub uploaded_manifests: usize,
}

pub async fn sync_project(
    project: &Project,
    destination: &Path,
    options: SyncOptions,
) -> Result<SyncSummary> {
    std::fs::create_dir_all(destination)?;
    if options.resume {
        compact_sync_state(project, destination)?;
    }
    let policy = Policy::from_project(project);
    let samples = manifest::read_samples(project)?;
    let chunks = manifest::read_chunks(project)?;
    let chunks_by_sample = group_chunks(&chunks);
    let chunks_by_id: HashMap<String, ChunkDescriptor> = chunks
        .iter()
        .map(|chunk| (chunk.chunk_id.clone(), chunk.clone()))
        .collect();
    let synced = if options.resume {
        read_verified_chunks(project, destination, &chunks_by_id)?
    } else {
        HashSet::new()
    };
    let mut candidates: Vec<Sample> = samples
        .into_iter()
        .filter(|sample| options.classes.contains(&sample.sync_class))
        .filter(|sample| policy.can_upload(sample))
        .collect();
    candidates.sort_by(|a, b| {
        priority_rank(&a.sync_class)
            .cmp(&priority_rank(&b.sync_class))
            .then_with(|| {
                b.priority_score
                    .partial_cmp(&a.priority_score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    let mut summary = SyncSummary::default();
    let mut uploaded_this_run = 0_usize;
    for sample in candidates {
        let Some(sample_chunks) = chunks_by_sample.get(&sample.sample_id) else {
            continue;
        };
        let mut all_verified = true;
        for chunk in sample_chunks {
            if synced.contains(&chunk.chunk_id) {
                summary.skipped_chunks += 1;
                continue;
            }
            if let Some(limit) = options.fail_after_chunks {
                if uploaded_this_run >= limit {
                    anyhow::bail!("simulated network failure after {limit} chunks");
                }
            }
            put_chunk(project, destination, chunk)?;
            let verified = verify_remote_chunk(destination, chunk)?;
            if !verified {
                anyhow::bail!(
                    "upload verification failed for chunk {} at {}",
                    chunk.chunk_id,
                    destination.display()
                );
            }
            all_verified &= verified;
            record_sync_state(project, destination, &sample.sample_id, chunk)?;
            append_event(
                project,
                &new_event(
                    &project.config.project.name,
                    Some(sample.sample_id.clone()),
                    "chunk_uploaded",
                    json!({ "chunk_id": chunk.chunk_id, "destination": destination }),
                ),
            )?;
            uploaded_this_run += 1;
            summary.uploaded_chunks += 1;
        }
        if all_verified {
            put_sample_manifest(destination, &sample)?;
            append_event(
                project,
                &new_event(
                    &project.config.project.name,
                    Some(sample.sample_id.clone()),
                    "sample_synced",
                    json!({ "destination": destination }),
                ),
            )?;
            summary.uploaded_manifests += 1;
        }
    }
    Ok(summary)
}

pub fn classes_from_csv(value: &str) -> Vec<SyncClass> {
    value
        .split(',')
        .filter_map(|class| parse_sync_class(class.trim()))
        .collect()
}

fn group_chunks(chunks: &[ChunkDescriptor]) -> HashMap<String, Vec<ChunkDescriptor>> {
    let mut map: HashMap<String, Vec<ChunkDescriptor>> = HashMap::new();
    for chunk in chunks {
        map.entry(chunk.sample_id.clone())
            .or_default()
            .push(chunk.clone());
    }
    for chunks in map.values_mut() {
        chunks.sort_by_key(|chunk| chunk.offset);
    }
    map
}

fn compact_sync_state(project: &Project, destination: &Path) -> Result<()> {
    let path = manifest::sync_state_path(project);
    let destination_key = destination.display().to_string();
    let mut kept = Vec::new();
    let mut seen = HashSet::new();
    for state in manifest::read_jsonl::<SyncState>(&path)? {
        if !state.verified || state.destination != destination_key {
            continue;
        }
        if seen.insert(state.chunk_id.clone()) {
            kept.push(state);
        }
    }
    manifest::write_jsonl(&path, &kept)?;
    Ok(())
}

fn record_sync_state(
    project: &Project,
    destination: &Path,
    sample_id: &str,
    chunk: &ChunkDescriptor,
) -> Result<()> {
    let destination_key = destination.display().to_string();
    let path = manifest::sync_state_path(project);
    let already = manifest::read_jsonl::<SyncState>(&path)?
        .into_iter()
        .any(|state| {
            state.verified
                && state.destination == destination_key
                && state.chunk_id == chunk.chunk_id
        });
    if already {
        return Ok(());
    }
    manifest::append_jsonl(
        &path,
        &SyncState {
            sample_id: sample_id.to_string(),
            chunk_id: chunk.chunk_id.clone(),
            destination: destination_key,
            verified: true,
            uploaded_at: cowcow_core::time::now_rfc3339(),
        },
    )
}

fn read_verified_chunks(
    project: &Project,
    destination: &Path,
    chunks_by_id: &HashMap<String, ChunkDescriptor>,
) -> Result<HashSet<String>> {
    let destination = destination.display().to_string();
    let mut verified_chunks = HashSet::new();
    for state in manifest::read_jsonl::<SyncState>(&manifest::sync_state_path(project))? {
        if !state.verified || state.destination != destination {
            continue;
        }
        let Some(chunk) = chunks_by_id.get(&state.chunk_id) else {
            continue;
        };
        if verify_remote_chunk(Path::new(&destination), chunk)? {
            verified_chunks.insert(state.chunk_id);
        }
    }
    Ok(verified_chunks)
}

fn put_chunk(project: &Project, destination: &Path, chunk: &ChunkDescriptor) -> Result<()> {
    let src = project.root.join(&chunk.local_path);
    let dest = remote_chunk_path(destination, chunk);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(src, dest)?;
    Ok(())
}

fn verify_remote_chunk(destination: &Path, chunk: &ChunkDescriptor) -> Result<bool> {
    let dest = remote_chunk_path(destination, chunk);
    if !dest.exists() {
        return Ok(false);
    }
    Ok(hash_file(&dest)? == chunk.hash)
}

fn remote_chunk_path(destination: &Path, chunk: &ChunkDescriptor) -> PathBuf {
    hash_to_chunk_path(&destination.join("chunks"), &chunk.hash)
}

fn put_sample_manifest(destination: &Path, sample: &Sample) -> Result<()> {
    let path = destination
        .join("manifests")
        .join(format!("{}.json", sample.sample_id));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(sample)?)?;
    Ok(())
}
