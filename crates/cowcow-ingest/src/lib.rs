pub mod audio;
pub mod file_walker;
pub mod image;
pub mod mcap;
pub mod modality;
pub mod video;

use anyhow::Result;
use cowcow_core::journal::{append_event, new_event};
use cowcow_core::manifest;
use cowcow_core::{hash_file, Project, QcStatus, Sample, SampleMetadata, SyncClass};
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;

pub fn ingest_path(project: &Project, input: &Path) -> Result<Vec<Sample>> {
    let mut samples = manifest::read_samples(project)?;
    let mut known_hashes: HashSet<String> = samples
        .iter()
        .map(|sample| sample.file_hash.clone())
        .collect();
    let files = file_walker::collect_files(input)?;
    let mut added = Vec::new();

    for path in files {
        let file_hash = hash_file(&path)?;
        if known_hashes.contains(&file_hash) {
            continue;
        }
        let sample = Sample {
            sample_id: format!("cowcow_sample_{}", ulid::Ulid::new()),
            project_id: project.config.project.name.clone(),
            source_path: path.clone(),
            modality: modality::detect_modality(&path),
            size_bytes: std::fs::metadata(&path)?.len(),
            file_hash: file_hash.clone(),
            created_at: cowcow_core::time::now_rfc3339(),
            metadata: SampleMetadata::default(),
            qc_status: QcStatus::Unknown,
            priority_score: None,
            sync_class: SyncClass::Normal,
            privacy_status: project.config.privacy.default_status.clone(),
            review_status: "unreviewed".to_string(),
        };
        append_event(
            project,
            &new_event(
                &project.config.project.name,
                Some(sample.sample_id.clone()),
                "sample_ingested",
                json!({ "source_path": path, "file_hash": file_hash }),
            ),
        )?;
        known_hashes.insert(sample.file_hash.clone());
        samples.push(sample.clone());
        added.push(sample);
    }

    manifest::write_samples(project, &samples)?;
    Ok(added)
}
