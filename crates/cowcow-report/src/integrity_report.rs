use anyhow::Result;
use cowcow_core::hash::hash_file;
use cowcow_core::manifest;
use cowcow_core::Project;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct IntegrityReport {
    pub corrupt_chunks: Vec<String>,
    pub missing_chunks: Vec<String>,
}

impl IntegrityReport {
    pub fn from_project(project: &Project) -> Result<Self> {
        let mut corrupt_chunks = Vec::new();
        let mut missing_chunks = Vec::new();
        for chunk in manifest::read_chunks(project)? {
            let path = project.root.join(&chunk.local_path);
            if !path.exists() {
                missing_chunks.push(chunk.chunk_id);
            } else if hash_file(&path)? != chunk.hash {
                corrupt_chunks.push(chunk.chunk_id);
            }
        }
        Ok(Self {
            corrupt_chunks,
            missing_chunks,
        })
    }
}
