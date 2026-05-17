pub mod audio_qc;
pub mod image_qc;
pub mod metadata_qc;
pub mod video_qc;

use anyhow::Result;
use cowcow_core::journal::{append_event, new_event};
use cowcow_core::manifest;
use cowcow_core::{Modality, Project, QcCheck, QcResult, QcStatus, Sample};
use serde_json::json;

pub trait QualityChecker {
    fn check(&self, sample: &Sample) -> Result<QcResult>;
}

#[derive(Debug, Clone, Default)]
pub struct LocalQualityChecker;

impl QualityChecker for LocalQualityChecker {
    fn check(&self, sample: &Sample) -> Result<QcResult> {
        let mut checks = vec![metadata_qc::metadata_check(sample)];
        match sample.modality {
            Modality::Audio => checks.extend(audio_qc::check_audio(sample)?),
            Modality::Image => checks.extend(image_qc::check_image(sample)?),
            Modality::Video => checks.extend(video_qc::check_video(sample)?),
            Modality::Binary => checks.push(readable_check(sample)?),
        }
        let status = rollup_status(&checks);
        Ok(QcResult {
            sample_id: sample.sample_id.clone(),
            status,
            checks,
        })
    }
}

pub fn run_qc(project: &Project) -> Result<Vec<QcResult>> {
    let checker = LocalQualityChecker;
    let mut samples = manifest::read_samples(project)?;
    let mut results = Vec::new();
    for sample in &mut samples {
        let result = checker.check(sample)?;
        sample.qc_status = result.status.clone();
        append_event(
            project,
            &new_event(
                &project.config.project.name,
                Some(sample.sample_id.clone()),
                "qc_completed",
                json!({ "status": result.status }),
            ),
        )?;
        results.push(result);
    }
    manifest::write_samples(project, &samples)?;
    std::fs::write(manifest::qc_path(project), "")?;
    for result in &results {
        manifest::append_jsonl(&manifest::qc_path(project), result)?;
    }
    Ok(results)
}

pub fn readable_check(sample: &Sample) -> Result<QcCheck> {
    let readable = std::fs::File::open(&sample.source_path).is_ok();
    Ok(QcCheck {
        name: "file_readable".to_string(),
        status: if readable {
            QcStatus::Pass
        } else {
            QcStatus::Fail
        },
        value: json!(readable),
        missing: Vec::new(),
    })
}

fn rollup_status(checks: &[QcCheck]) -> QcStatus {
    if checks.iter().any(|check| check.status == QcStatus::Fail) {
        QcStatus::Fail
    } else if checks.iter().any(|check| check.status == QcStatus::Warn) {
        QcStatus::Warn
    } else {
        QcStatus::Pass
    }
}
