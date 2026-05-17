use anyhow::Result;
use cowcow_core::{QcCheck, QcStatus, Sample};
use serde_json::json;

pub fn check_image(sample: &Sample) -> Result<Vec<QcCheck>> {
    Ok(vec![
        super::readable_check(sample)?,
        QcCheck {
            name: "image_dimensions".to_string(),
            status: QcStatus::Warn,
            value: json!(null),
            missing: vec!["dimensions".to_string()],
        },
        QcCheck {
            name: "blur_estimate".to_string(),
            status: QcStatus::Warn,
            value: json!("placeholder"),
            missing: Vec::new(),
        },
    ])
}
