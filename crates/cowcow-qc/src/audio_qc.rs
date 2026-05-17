use anyhow::Result;
use cowcow_core::{QcCheck, QcStatus, Sample};
use serde_json::json;

pub fn check_audio(sample: &Sample) -> Result<Vec<QcCheck>> {
    let mut checks = vec![super::readable_check(sample)?];
    let is_wav = sample
        .source_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("wav"))
        .unwrap_or(false);
    if is_wav {
        match hound::WavReader::open(&sample.source_path) {
            Ok(reader) => {
                let spec = reader.spec();
                let duration = reader.duration() as f64 / spec.sample_rate as f64;
                checks.push(QcCheck {
                    name: "duration_seconds".to_string(),
                    status: QcStatus::Pass,
                    value: json!(duration),
                    missing: Vec::new(),
                });
                checks.push(QcCheck {
                    name: "audio_format".to_string(),
                    status: QcStatus::Pass,
                    value: json!({ "sample_rate": spec.sample_rate, "channels": spec.channels }),
                    missing: Vec::new(),
                });
            }
            Err(_) => checks.push(QcCheck {
                name: "wav_readable".to_string(),
                status: QcStatus::Warn,
                value: json!(false),
                missing: Vec::new(),
            }),
        }
    } else {
        checks.push(QcCheck {
            name: "duration_seconds".to_string(),
            status: QcStatus::Warn,
            value: json!(null),
            missing: vec!["duration".to_string()],
        });
    }
    Ok(checks)
}
