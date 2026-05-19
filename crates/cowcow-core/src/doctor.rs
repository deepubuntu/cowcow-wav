use anyhow::Result;
use serde::Serialize;
use std::path::Path;

use crate::manifest;
use crate::project::Project;

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub project_root: String,
    pub sample_count: usize,
    pub chunk_count: usize,
    pub qc_results: usize,
    pub priority_results: usize,
    pub sync_state_records: usize,
    pub issues: Vec<String>,
}

pub fn run(project: &Project) -> Result<DoctorReport> {
    let mut issues = Vec::new();
    let required_dirs = [
        project.cowcow_dir(),
        project.chunks_dir(),
        project.manifests_dir(),
        project.queue_dir(),
        project.reports_dir(),
    ];
    for dir in required_dirs {
        if !dir.exists() {
            issues.push(format!("missing directory: {}", dir.display()));
        }
    }

    let samples = manifest::read_samples(project)?;
    let chunks = manifest::read_chunks(project)?;
    let qc = manifest::read_jsonl::<serde_json::Value>(&manifest::qc_path(project))?;
    let priority =
        manifest::read_jsonl::<serde_json::Value>(&manifest::priority_path(project))?;
    let sync_state =
        manifest::read_jsonl::<serde_json::Value>(&manifest::sync_state_path(project))?;

    if samples.is_empty() {
        issues.push("no samples ingested yet".to_string());
    }
    for sample in &samples {
        let path = resolve_source_path(&sample.source_path);
        if !path.exists() {
            issues.push(format!(
                "missing source file for sample {}: {}",
                sample.sample_id,
                sample.source_path.display()
            ));
        }
    }
    if !samples.is_empty() && chunks.is_empty() {
        issues.push("samples exist but no chunks; run chunk".to_string());
    }

    Ok(DoctorReport {
        project_root: project.root.display().to_string(),
        sample_count: samples.len(),
        chunk_count: chunks.len(),
        qc_results: qc.len(),
        priority_results: priority.len(),
        sync_state_records: sync_state.len(),
        issues,
    })
}

fn resolve_source_path(path: &Path) -> std::path::PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    }
}
