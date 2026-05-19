use anyhow::Result;
use cowcow_core::{run_doctor, Project};
use std::path::Path;

pub fn run(project_dir: &Path) -> Result<()> {
    let project = Project::open(project_dir)?;
    let report = run_doctor(&project)?;
    println!("CowCow doctor: {}", report.project_root);
    println!("  samples: {}", report.sample_count);
    println!("  chunks: {}", report.chunk_count);
    println!("  qc results: {}", report.qc_results);
    println!("  priority results: {}", report.priority_results);
    println!("  sync state records: {}", report.sync_state_records);
    if report.issues.is_empty() {
        println!("  status: ok");
    } else {
        println!("  status: issues found");
        for issue in &report.issues {
            println!("  - {issue}");
        }
    }
    Ok(())
}
