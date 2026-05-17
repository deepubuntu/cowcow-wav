use anyhow::Result;
use cowcow_core::Project;
use cowcow_sync::{classes_from_csv, SyncOptions};
use std::path::Path;

pub async fn run(
    project_dir: &Path,
    destination: &Path,
    resume: bool,
    priority: &str,
    fail_after_chunks: Option<usize>,
) -> Result<()> {
    let project = Project::open(project_dir)?;
    let summary = cowcow_sync::sync_project(
        &project,
        destination,
        SyncOptions {
            classes: classes_from_csv(priority),
            resume,
            fail_after_chunks,
        },
    )
    .await?;
    println!(
        "Uploaded {} chunk(s), skipped {} already-verified chunk(s), wrote {} sample manifest(s)",
        summary.uploaded_chunks, summary.skipped_chunks, summary.uploaded_manifests
    );
    Ok(())
}
