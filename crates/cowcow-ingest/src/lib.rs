pub mod audio;
pub mod file_walker;
pub mod image;
pub mod fixture_manifest;
pub mod mcap;
pub mod modality;
pub mod video;

use anyhow::{bail, Context, Result};
use cowcow_core::journal::{append_event, new_event};
use cowcow_core::manifest as store;
use cowcow_core::{hash_file, Project, QcStatus, Sample, SampleMetadata, SyncClass};
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct IngestResult {
    pub added: Vec<Sample>,
    pub skipped_duplicates: usize,
    pub files_seen: usize,
}

pub fn ingest_path(project: &Project, input: &Path) -> Result<IngestResult> {
    let input = input
        .canonicalize()
        .with_context(|| format!("ingest path not found: {}", input.display()))?;
    let fixture_manifest = fixture_manifest::load_fixture_manifest(&input)?;
    let mut samples = store::read_samples(project)?;
    let mut known_hashes: HashSet<String> = samples
        .iter()
        .map(|sample| sample.file_hash.clone())
        .collect();
    let files = file_walker::collect_files(&input)?;
    let mut result = IngestResult {
        files_seen: files.len(),
        ..Default::default()
    };

    for path in files {
        let file_hash = hash_file(&path)?;
        if known_hashes.contains(&file_hash) {
            result.skipped_duplicates += 1;
            continue;
        }
        let rel_key = path
            .strip_prefix(&input)
            .unwrap_or(&path)
            .to_path_buf();
        let mut sample = Sample {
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
        if let Some(entry) = fixture_manifest.get(&rel_key) {
            fixture_manifest::apply_fixture_overlay(&mut sample, entry);
        }
        append_event(
            project,
            &new_event(
                &project.config.project.name,
                Some(sample.sample_id.clone()),
                "sample_ingested",
                json!({
                    "source_path": sample.source_path,
                    "file_hash": file_hash,
                    "modality": format!("{:?}", sample.modality).to_ascii_lowercase(),
                }),
            ),
        )?;
        known_hashes.insert(sample.file_hash.clone());
        samples.push(sample.clone());
        result.added.push(sample);
    }

    if result.files_seen == 0 {
        bail!("no files found under {}", input.display());
    }

    store::write_samples(project, &samples)?;
    Ok(result)
}
