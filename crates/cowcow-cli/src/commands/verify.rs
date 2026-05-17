use anyhow::{bail, Result};
use cowcow_core::hash::hash_file;
use cowcow_core::journal::{append_event, new_event};
use cowcow_core::manifest;
use cowcow_core::Project;
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;

pub fn run(project_dir: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let samples = manifest::read_samples(&project)?;
    let sample_ids: HashSet<_> = samples
        .iter()
        .map(|sample| sample.sample_id.clone())
        .collect();
    let chunks = manifest::read_chunks(&project)?;
    let mut failures = Vec::new();

    for chunk in &chunks {
        if !sample_ids.contains(&chunk.sample_id) {
            failures.push(format!(
                "chunk {} references missing sample {}",
                chunk.chunk_id, chunk.sample_id
            ));
        }
        let path = project.root.join(&chunk.local_path);
        if !path.exists() {
            failures.push(format!("missing chunk {}", chunk.chunk_id));
            continue;
        }
        if hash_file(&path)? != chunk.hash {
            failures.push(format!("corrupt chunk {}", chunk.chunk_id));
        }
    }

    append_event(
        &project,
        &new_event(
            &project.config.project.name,
            None,
            "verify_completed",
            json!({ "failure_count": failures.len() }),
        ),
    )?;

    if !failures.is_empty() {
        for failure in &failures {
            eprintln!("{failure}");
        }
        bail!("integrity verification failed");
    }
    println!("Verification passed for {} chunk(s)", chunks.len());
    Ok(())
}
