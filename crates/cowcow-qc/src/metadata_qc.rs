use cowcow_core::{QcCheck, QcStatus, Sample};
use serde_json::json;

pub fn metadata_check(sample: &Sample) -> QcCheck {
    let mut missing = Vec::new();
    if sample.metadata.device_id == "unknown" {
        missing.push("device_id".to_string());
    }
    if sample.metadata.sensor_id == "unknown" {
        missing.push("sensor_id".to_string());
    }
    QcCheck {
        name: "metadata_complete".to_string(),
        status: if missing.is_empty() {
            QcStatus::Pass
        } else {
            QcStatus::Warn
        },
        value: json!(missing.is_empty()),
        missing,
    }
}
