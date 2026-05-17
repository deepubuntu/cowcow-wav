use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Modality {
    Audio,
    Image,
    Video,
    Binary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum QcStatus {
    Unknown,
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum SyncClass {
    Urgent,
    High,
    Normal,
    Low,
    Hold,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleMetadata {
    pub device_id: String,
    pub sensor_id: String,
    pub timestamp_start: Option<String>,
    pub timestamp_end: Option<String>,
    pub location_precision: String,
    pub tags: Vec<String>,
    pub consent_status: String,
}

impl Default for SampleMetadata {
    fn default() -> Self {
        Self {
            device_id: "unknown".to_string(),
            sensor_id: "unknown".to_string(),
            timestamp_start: None,
            timestamp_end: None,
            location_precision: "none".to_string(),
            tags: Vec::new(),
            consent_status: "unknown".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sample {
    pub sample_id: String,
    pub project_id: String,
    pub source_path: PathBuf,
    pub modality: Modality,
    pub size_bytes: u64,
    pub file_hash: String,
    pub created_at: String,
    pub metadata: SampleMetadata,
    pub qc_status: QcStatus,
    pub priority_score: Option<f32>,
    pub sync_class: SyncClass,
    pub privacy_status: String,
    pub review_status: String,
}

impl Sample {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.metadata
            .tags
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(tag))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkDescriptor {
    pub chunk_id: String,
    pub sample_id: String,
    pub offset: u64,
    pub size_bytes: u64,
    pub hash: String,
    pub compression: String,
    pub local_path: PathBuf,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QcCheck {
    pub name: String,
    pub status: QcStatus,
    pub value: serde_json::Value,
    #[serde(default)]
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QcResult {
    pub sample_id: String,
    pub status: QcStatus,
    pub checks: Vec<QcCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityResult {
    pub sample_id: String,
    pub priority_score: f32,
    pub sync_class: SyncClass,
    pub reasons: Vec<String>,
    pub decision_type: String,
}
