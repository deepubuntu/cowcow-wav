use anyhow::Result;
use cowcow_core::hash::{hash_file, hash_to_chunk_path};
use cowcow_core::manifest;
use cowcow_core::{Project, SyncClass};
use cowcow_sync::{classes_from_csv, SyncOptions};
use std::collections::HashSet;
use std::fs;

#[tokio::test]
async fn priority_sync_resumes_and_verifies_integrity() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let project_dir = temp.path().join("fleet-demo");
    let input_dir = temp.path().join("input");
    let remote_dir = temp.path().join("remote");
    fs::create_dir_all(&input_dir)?;

    for idx in 0..5 {
        fs::write(
            input_dir.join(format!("sample-{idx}.mp4")),
            format!("sample-{idx}-payload-repeat-repeat"),
        )?;
    }

    let project = Project::init(&project_dir, "fleet-demo")?;
    cowcow_ingest::ingest_path(&project, &input_dir)?;

    let mut samples = manifest::read_samples(&project)?;
    samples[0].metadata.tags.push("safety".to_string());
    samples[1].metadata.tags.push("routine".to_string());
    samples[4].privacy_status = "unsafe".to_string();
    manifest::write_samples(&project, &samples)?;

    cowcow_core::chunk::chunk_all(&project, 8)?;
    cowcow_qc::run_qc(&project)?;
    cowcow_priority::run_scoring(&project)?;

    let interrupted = cowcow_sync::sync_project(
        &project,
        &remote_dir,
        SyncOptions {
            classes: classes_from_csv("urgent,high,normal"),
            resume: true,
            fail_after_chunks: Some(2),
        },
    )
    .await;
    assert!(interrupted.is_err());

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

    let samples = manifest::read_samples(&project)?;
    let chunks = manifest::read_chunks(&project)?;
    for chunk in &chunks {
        let local = project.root.join(&chunk.local_path);
        assert!(local.exists());
        assert_eq!(hash_file(&local)?, chunk.hash);
    }

    let held: HashSet<_> = samples
        .iter()
        .filter(|sample| sample.sync_class == SyncClass::Hold)
        .map(|sample| sample.sample_id.clone())
        .collect();
    let uploadable: HashSet<_> = samples
        .iter()
        .filter(|sample| sample.sync_class != SyncClass::Hold)
        .map(|sample| sample.sample_id.clone())
        .collect();

    for chunk in chunks
        .iter()
        .filter(|chunk| uploadable.contains(&chunk.sample_id))
    {
        let remote = hash_to_chunk_path(&remote_dir.join("chunks"), &chunk.hash);
        assert!(remote.exists());
        assert_eq!(hash_file(&remote)?, chunk.hash);
    }
    for sample_id in &held {
        assert!(!remote_dir
            .join("manifests")
            .join(format!("{sample_id}.json"))
            .exists());
    }

    fs::remove_dir_all(&remote_dir)?;
    let resync = cowcow_sync::sync_project(
        &project,
        &remote_dir,
        SyncOptions {
            classes: classes_from_csv("urgent,high,normal"),
            resume: true,
            fail_after_chunks: None,
        },
    )
    .await?;
    let uploadable_chunk_count = chunks
        .iter()
        .filter(|chunk| uploadable.contains(&chunk.sample_id))
        .count();
    assert_eq!(resync.uploaded_chunks, uploadable_chunk_count);
    assert_eq!(resync.skipped_chunks, 0);

    cowcow_report::generate_reports(&project)?;
    assert!(project.reports_dir().join("dataset_card.json").exists());
    assert!(project.reports_dir().join("dataset_card.md").exists());
    assert!(project.reports_dir().join("integrity_report.json").exists());
    assert!(project.reports_dir().join("sync_report.json").exists());

    let journal = fs::read_to_string(project.cowcow_dir().join("journal.jsonl"))?;
    for event_type in [
        "sample_ingested",
        "chunking_completed",
        "qc_completed",
        "priority_scored",
        "chunk_uploaded",
    ] {
        assert!(journal.contains(event_type), "missing {event_type}");
    }

    let first_uploaded_line = journal
        .lines()
        .find(|line| line.contains("\"chunk_uploaded\""))
        .expect("expected at least one chunk upload event");
    let urgent_sample = samples
        .iter()
        .find(|sample| sample.sync_class == SyncClass::Urgent)
        .expect("expected urgent sample");
    assert!(first_uploaded_line.contains(&urgent_sample.sample_id));

    Ok(())
}
