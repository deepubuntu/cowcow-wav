use anyhow::Result;
use cowcow_core::{QcCheck, QcStatus, Sample};
use serde_json::json;

pub fn check_video(sample: &Sample) -> Result<Vec<QcCheck>> {
    Ok(vec![
        super::readable_check(sample)?,
        QcCheck {
            name: "video_duration".to_string(),
            status: QcStatus::Warn,
            value: json!("placeholder"),
            missing: Vec::new(),
        },
        QcCheck {
            name: "ffprobe_metadata".to_string(),
            status: QcStatus::Warn,
            value: json!("not_available_in_mvp"),
            missing: Vec::new(),
        },
    ])
}
