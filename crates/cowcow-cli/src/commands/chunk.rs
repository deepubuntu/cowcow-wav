use anyhow::Result;
use cowcow_core::{parse_chunk_size, Project};
use std::path::Path;

pub fn run(project_dir: &Path, chunk_size: &str) -> Result<()> {
    let project = Project::open(project_dir)?;
    let chunk_size = parse_chunk_size(chunk_size)?;
    let chunks = cowcow_core::chunk::chunk_all(&project, chunk_size)?;
    println!("Prepared {} chunk record(s)", chunks.len());
    Ok(())
}
