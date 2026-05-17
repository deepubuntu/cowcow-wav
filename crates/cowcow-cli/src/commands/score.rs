use anyhow::Result;
use cowcow_core::Project;
use std::path::Path;

pub fn run(project_dir: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let results = cowcow_priority::run_scoring(&project)?;
    println!("Scored {} sample(s)", results.len());
    Ok(())
}
