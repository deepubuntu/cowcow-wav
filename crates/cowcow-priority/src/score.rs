use anyhow::Result;
use cowcow_core::journal::{append_event, new_event};
use cowcow_core::manifest;
use cowcow_core::{Modality, PriorityResult, Project, QcResult, QcStatus, Sample, SyncClass};
use cowcow_policy::Policy;
use serde_json::json;

pub trait PriorityScorer {
    fn score(
        &self,
        sample: &Sample,
        qc: Option<&QcResult>,
        policy: &Policy,
    ) -> Result<PriorityResult>;
}

#[derive(Debug, Clone, Default)]
pub struct RuleBasedScorer;

impl PriorityScorer for RuleBasedScorer {
    fn score(
        &self,
        sample: &Sample,
        qc: Option<&QcResult>,
        policy: &Policy,
    ) -> Result<PriorityResult> {
        let mut score = 0.45_f32;
        let mut reasons = Vec::new();
        let mut class = SyncClass::Normal;

        if policy.should_hold(sample) {
            return Ok(PriorityResult {
                sample_id: sample.sample_id.clone(),
                priority_score: 0.0,
                sync_class: SyncClass::Hold,
                reasons: vec!["policy or privacy status requires local hold".to_string()],
                decision_type: "rule_based_v0".to_string(),
            });
        }

        for tag in &sample.metadata.tags {
            let tag = tag.to_ascii_lowercase();
            if [
                "safety",
                "collision",
                "near_collision",
                "hard_braking",
                "sensor_failure",
                "rare_event",
            ]
            .contains(&tag.as_str())
            {
                score = score.max(0.95);
                class = SyncClass::Urgent;
                reasons.push(format!("{} tag requires urgent sync", tag));
            }
        }

        if matches!(sample.modality, Modality::Video) {
            score += 0.18;
            reasons.push("video modality is high-value physical AI evidence".to_string());
        } else if matches!(sample.modality, Modality::Image) {
            score += 0.10;
            reasons.push("image modality is useful for inspection and scene review".to_string());
        }

        if let Some(qc) = qc {
            match qc.status {
                QcStatus::Warn => {
                    score += 0.14;
                    reasons.push("qc warning requires review and should not be buried".to_string());
                }
                QcStatus::Fail => {
                    score += 0.20;
                    reasons.push("qc failure may reveal sensor or capture failure".to_string());
                }
                QcStatus::Pass => reasons.push("qc passed basic local checks".to_string()),
                QcStatus::Unknown => reasons.push("qc status is unknown".to_string()),
            }
        }

        if sample.metadata.device_id == "unknown" || sample.metadata.sensor_id == "unknown" {
            score += 0.08;
            reasons.push("metadata incomplete but recoverable".to_string());
        }

        let score = score.clamp(0.0, 1.0);
        if class != SyncClass::Urgent {
            class = if score >= 0.75 {
                SyncClass::High
            } else if score >= 0.35 {
                SyncClass::Normal
            } else {
                SyncClass::Low
            };
        }
        if reasons.is_empty() {
            reasons.push("ordinary valid sample".to_string());
        }
        Ok(PriorityResult {
            sample_id: sample.sample_id.clone(),
            priority_score: score,
            sync_class: class,
            reasons,
            decision_type: "rule_based_v0".to_string(),
        })
    }
}

pub fn run_scoring(project: &Project) -> Result<Vec<PriorityResult>> {
    let policy = Policy::from_project(project);
    let scorer = RuleBasedScorer;
    let qc = manifest::read_qc_map(project)?;
    let mut samples = manifest::read_samples(project)?;
    let mut results = Vec::new();
    for sample in &mut samples {
        let result = scorer.score(sample, qc.get(&sample.sample_id), &policy)?;
        sample.priority_score = Some(result.priority_score);
        sample.sync_class = result.sync_class.clone();
        append_event(
            project,
            &new_event(
                &project.config.project.name,
                Some(sample.sample_id.clone()),
                "priority_scored",
                json!({ "sync_class": result.sync_class, "priority_score": result.priority_score, "reasons": result.reasons }),
            ),
        )?;
        results.push(result);
    }
    manifest::write_samples(project, &samples)?;
    std::fs::write(manifest::priority_path(project), "")?;
    for result in &results {
        manifest::append_jsonl(&manifest::priority_path(project), result)?;
    }
    Ok(results)
}
