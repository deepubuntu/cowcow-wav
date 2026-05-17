use anyhow::Result;
use cowcow_core::manifest;
use cowcow_core::{Modality, Project, QcStatus, SyncClass};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct DatasetCard {
    pub project: String,
    pub sample_count: usize,
    pub modality_breakdown: BTreeMap<String, usize>,
    pub total_bytes: u64,
    pub chunk_count: usize,
    pub dedup_ratio: f64,
    pub qc: BTreeMap<String, usize>,
    pub priority_distribution: BTreeMap<String, usize>,
    pub held_samples: usize,
    pub missing_metadata: usize,
    pub top_priority_samples: Vec<TopPrioritySample>,
}

#[derive(Debug, Serialize)]
pub struct TopPrioritySample {
    pub sample_id: String,
    pub priority_score: f32,
    pub sync_class: SyncClass,
}

pub fn generate_reports(project: &Project) -> Result<DatasetCard> {
    let samples = manifest::read_samples(project)?;
    let chunks = manifest::read_chunks(project)?;
    let mut modality_breakdown = BTreeMap::new();
    let mut qc = BTreeMap::new();
    let mut priority_distribution = BTreeMap::new();
    let mut missing_metadata = 0;
    for sample in &samples {
        *modality_breakdown
            .entry(format_modality(&sample.modality))
            .or_insert(0) += 1;
        *qc.entry(format_qc(&sample.qc_status)).or_insert(0) += 1;
        *priority_distribution
            .entry(format!("{:?}", sample.sync_class).to_ascii_lowercase())
            .or_insert(0) += 1;
        if sample.metadata.device_id == "unknown" || sample.metadata.sensor_id == "unknown" {
            missing_metadata += 1;
        }
    }
    let total_logical: u64 = chunks.iter().map(|chunk| chunk.size_bytes).sum();
    let unique: std::collections::HashSet<_> = chunks.iter().map(|chunk| &chunk.hash).collect();
    let unique_bytes: u64 = unique
        .iter()
        .filter_map(|hash| chunks.iter().find(|chunk| &&chunk.hash == hash))
        .map(|chunk| chunk.size_bytes)
        .sum();
    let dedup_ratio = if total_logical == 0 {
        1.0
    } else {
        unique_bytes as f64 / total_logical as f64
    };
    let mut top_priority_samples: Vec<_> = samples
        .iter()
        .filter_map(|sample| {
            Some(TopPrioritySample {
                sample_id: sample.sample_id.clone(),
                priority_score: sample.priority_score?,
                sync_class: sample.sync_class.clone(),
            })
        })
        .collect();
    top_priority_samples.sort_by(|a, b| {
        b.priority_score
            .partial_cmp(&a.priority_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    top_priority_samples.truncate(10);

    let card = DatasetCard {
        project: project.config.project.name.clone(),
        sample_count: samples.len(),
        modality_breakdown,
        total_bytes: samples.iter().map(|sample| sample.size_bytes).sum(),
        chunk_count: chunks.len(),
        dedup_ratio,
        qc,
        priority_distribution,
        held_samples: samples
            .iter()
            .filter(|sample| sample.sync_class == SyncClass::Hold)
            .count(),
        missing_metadata,
        top_priority_samples,
    };
    manifest::write_json(&project.reports_dir().join("dataset_card.json"), &card)?;
    manifest::write_json(
        &project.reports_dir().join("integrity_report.json"),
        &integrity_report::IntegrityReport::from_project(project)?,
    )?;
    manifest::write_json(
        &project.reports_dir().join("sync_report.json"),
        &sync_report::SyncReport::from_project(project)?,
    )?;
    std::fs::write(
        project.reports_dir().join("dataset_card.md"),
        render_markdown(&card),
    )?;
    Ok(card)
}

fn render_markdown(card: &DatasetCard) -> String {
    format!(
        "# CowCow Dataset Card\n\nProject: {}\n\nSamples: {}\n\nTotal bytes: {}\n\nChunks: {}\n\nHeld samples: {}\n\nMissing metadata: {}\n",
        card.project, card.sample_count, card.total_bytes, card.chunk_count, card.held_samples, card.missing_metadata
    )
}

fn format_modality(modality: &Modality) -> String {
    format!("{:?}", modality).to_ascii_lowercase()
}

fn format_qc(status: &QcStatus) -> String {
    format!("{:?}", status).to_ascii_lowercase()
}

use crate::{integrity_report, sync_report};
