use anyhow::Result;
use cowcow_core::Project;
use std::path::Path;

pub fn run(project_dir: &Path, input: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let samples = cowcow_ingest::ingest_path(&project, input)?;
    println!("Ingested {} new sample(s)", samples.len());
    Ok(())
}
