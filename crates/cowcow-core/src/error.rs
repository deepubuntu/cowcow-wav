use thiserror::Error;

#[derive(Debug, Error)]
pub enum CowcowError {
    #[error("project is not initialized at {0}")]
    ProjectNotInitialized(String),
    #[error("manifest integrity failed: {0}")]
    Integrity(String),
}
