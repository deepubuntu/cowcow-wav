use anyhow::Result;
use cowcow_core::Project;
use std::path::Path;

pub fn run(project_dir: &Path, input: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let result = cowcow_ingest::ingest_path(&project, input)?;
    println!(
        "Ingested {} new sample(s), skipped {} duplicate(s), scanned {} file(s)",
        result.added.len(),
        result.skipped_duplicates,
        result.files_seen
    );
    Ok(())
}
