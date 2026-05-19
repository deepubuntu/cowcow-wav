use anyhow::{Context, Result};
use cowcow_core::Sample;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct FixtureManifestEntry {
    pub file: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub device_id: Option<String>,
    pub sensor_id: Option<String>,
    pub privacy_status: Option<String>,
    pub consent_status: Option<String>,
}

pub fn load_fixture_manifest(input: &Path) -> Result<HashMap<PathBuf, FixtureManifestEntry>> {
    let path = input.join("manifest.jsonl");
    if !path.is_file() {
        return Ok(HashMap::new());
    }
    let mut map = HashMap::new();
    for line in fs::read_to_string(&path)?.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let entry: FixtureManifestEntry =
            serde_json::from_str(line).with_context(|| format!("invalid manifest line: {line}"))?;
        map.insert(PathBuf::from(&entry.file), entry);
    }
    Ok(map)
}

pub fn apply_fixture_overlay(sample: &mut Sample, entry: &FixtureManifestEntry) {
    if let Some(device_id) = &entry.device_id {
        sample.metadata.device_id = device_id.clone();
    }
    if let Some(sensor_id) = &entry.sensor_id {
        sample.metadata.sensor_id = sensor_id.clone();
    }
    if let Some(consent) = &entry.consent_status {
        sample.metadata.consent_status = consent.clone();
    }
    if let Some(privacy) = &entry.privacy_status {
        sample.privacy_status = privacy.clone();
    }
    if !entry.tags.is_empty() {
        sample.metadata.tags = entry.tags.clone();
    }
}
