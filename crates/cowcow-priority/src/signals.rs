use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiSignal {
    pub novelty: Option<f32>,
    pub uncertainty: Option<f32>,
    pub safety_event: bool,
}
