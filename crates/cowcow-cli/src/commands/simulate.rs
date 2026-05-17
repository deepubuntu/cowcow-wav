use anyhow::Result;
use cowcow_core::Project;
use cowcow_sync::{classes_from_csv, SyncOptions};
use std::path::Path;

pub async fn network_failure(
    project_dir: &Path,
    destination: &Path,
    after_chunks: usize,
    priority: &str,
) -> Result<()> {
    let project = Project::open(project_dir)?;
    let first = cowcow_sync::sync_project(
        &project,
        destination,
        SyncOptions {
            classes: classes_from_csv(priority),
            resume: true,
            fail_after_chunks: Some(after_chunks),
        },
    )
    .await;
    if let Err(error) = first {
        println!("Simulated failure: {error}");
    }
    let summary = cowcow_sync::sync_project(
        &project,
        destination,
        SyncOptions {
            classes: classes_from_csv(priority),
            resume: true,
            fail_after_chunks: None,
        },
    )
    .await?;
    println!(
        "Resume completed: uploaded {} chunk(s), skipped {} already-verified chunk(s)",
        summary.uploaded_chunks, summary.skipped_chunks
    );
    Ok(())
}
