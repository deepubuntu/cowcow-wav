use anyhow::Result;
use async_trait::async_trait;
use cowcow_core::ChunkDescriptor;

#[derive(Debug, Clone)]
pub struct PutResult {
    pub verified: bool,
}

#[async_trait]
pub trait SyncSink {
    async fn put_chunk(&self, chunk: &ChunkDescriptor) -> Result<PutResult>;
    async fn verify_chunk(&self, chunk: &ChunkDescriptor) -> Result<bool>;
}
