use anyhow::Result;
use async_trait::async_trait;
use cowcow_core::Sample;

use crate::adapter::{AiAdapter, AiSignal};

#[derive(Debug, Clone, Default)]
pub struct MockAiAdapter;

#[async_trait]
impl AiAdapter for MockAiAdapter {
    async fn classify_sample(&self, _sample: &Sample) -> Result<AiSignal> {
        Ok(AiSignal::default())
    }
}
