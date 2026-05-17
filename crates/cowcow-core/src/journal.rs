use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::OpenOptions;
use std::io::Write;

use crate::project::Project;
use crate::time::now_rfc3339;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEvent {
    pub event_id: String,
    pub project_id: String,
    pub sample_id: Option<String>,
    pub event_type: String,
    pub timestamp: String,
    pub payload: Value,
}

pub fn new_event(
    project_id: &str,
    sample_id: Option<String>,
    event_type: &str,
    payload: Value,
) -> JournalEvent {
    JournalEvent {
        event_id: format!("cowcow_evt_{}", ulid::Ulid::new()),
        project_id: project_id.to_string(),
        sample_id,
        event_type: event_type.to_string(),
        timestamp: now_rfc3339(),
        payload,
    }
}

pub fn append_event(project: &Project, event: &JournalEvent) -> Result<()> {
    let path = project.cowcow_dir().join("journal.jsonl");
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{}", serde_json::to_string(event)?)?;
    Ok(())
}
