use anyhow::Result;
use cowcow_core::manifest;
use cowcow_core::Project;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SyncReport {
    pub verified_uploaded_chunks: usize,
}

impl SyncReport {
    pub fn from_project(project: &Project) -> Result<Self> {
        let states: Vec<serde_json::Value> =
            manifest::read_jsonl(&manifest::sync_state_path(project))?;
        Ok(Self {
            verified_uploaded_chunks: states.len(),
        })
    }
}
