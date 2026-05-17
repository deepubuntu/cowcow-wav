use anyhow::Result;
use cowcow_core::Project;
use std::path::Path;

pub fn run(project_dir: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let card = cowcow_report::generate_reports(&project)?;
    println!(
        "Generated reports for {} sample(s) at {}",
        card.sample_count,
        project.reports_dir().display()
    );
    Ok(())
}
