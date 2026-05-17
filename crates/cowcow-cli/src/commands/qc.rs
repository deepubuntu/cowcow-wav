use anyhow::Result;
use cowcow_core::Project;
use std::path::Path;

pub fn run(project_dir: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let results = cowcow_qc::run_qc(&project)?;
    println!("QC completed for {} sample(s)", results.len());
    Ok(())
}
