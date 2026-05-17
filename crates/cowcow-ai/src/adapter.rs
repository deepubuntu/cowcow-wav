use anyhow::Result;
use async_trait::async_trait;
use cowcow_core::Sample;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiSignal {
    pub novelty: Option<f32>,
    pub uncertainty: Option<f32>,
    pub safety_event: bool,
}

#[async_trait]
pub trait AiAdapter {
    async fn classify_sample(&self, sample: &Sample) -> Result<AiSignal>;
}
