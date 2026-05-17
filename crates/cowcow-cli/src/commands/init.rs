use anyhow::Result;
use cowcow_core::Project;

pub fn run(project_name: &str) -> Result<()> {
    Project::init(project_name, project_name)?;
    println!("Initialized CowCow project at {project_name}");
    Ok(())
}
