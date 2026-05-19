use anyhow::Result;
use cowcow_core::manifest;
use cowcow_core::{Project, SyncClass};
use cowcow_sync::{classes_from_csv, SyncOptions};
use std::path::PathBuf;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/fixtures")
}

#[tokio::test]
async fn fixtures_manifest_applies_tags_and_hold() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let project_dir = temp.path().join("fleet-demo");
    let remote_dir = temp.path().join("remote");
    let fixtures = fixtures_dir();
    assert!(
        fixtures.join("manifest.jsonl").exists(),
        "run ./scripts/generate-fixtures.sh first"
    );

    let project = Project::init(&project_dir, "fleet-demo")?;
    let ingest = cowcow_ingest::ingest_path(&project, &fixtures)?;
    assert!(ingest.added.len() >= 8);

    cowcow_core::chunk::chunk_all(&project, 16 * 1024)?;
    cowcow_qc::run_qc(&project)?;
    cowcow_priority::run_scoring(&project)?;

    let samples = manifest::read_samples(&project)?;
    let urgent = samples
        .iter()
        .any(|s| s.sync_class == SyncClass::Urgent && s.has_tag("safety"));
    assert!(urgent, "near_miss fixture should produce urgent safety sample");

    let held = samples
        .iter()
        .filter(|s| s.sync_class == SyncClass::Hold)
        .count();
    assert!(held >= 1, "private fixture should be on hold");

    cowcow_sync::sync_project(
        &project,
        &remote_dir,
        SyncOptions {
            classes: classes_from_csv("urgent,high,normal"),
            resume: true,
            fail_after_chunks: None,
        },
    )
    .await?;

    for sample in samples.iter().filter(|s| s.sync_class == SyncClass::Hold) {
        assert!(
            !remote_dir
                .join("manifests")
                .join(format!("{}.json", sample.sample_id))
                .exists()
        );
    }

    Ok(())
}
