use cowcow_core::{Project, Sample, SyncClass};

#[derive(Debug, Clone)]
pub struct Policy {
    pub upload_classes: Vec<SyncClass>,
}

impl Policy {
    pub fn from_project(project: &Project) -> Self {
        let upload_classes = project
            .config
            .sync
            .upload_classes
            .iter()
            .filter_map(|class| parse_sync_class(class))
            .collect();
        Self { upload_classes }
    }

    pub fn should_hold(&self, sample: &Sample) -> bool {
        sample.privacy_status == "unsafe"
            || sample.metadata.consent_status == "missing"
            || sample.sync_class == SyncClass::Hold
    }

    pub fn can_upload(&self, sample: &Sample) -> bool {
        !self.should_hold(sample) && self.upload_classes.contains(&sample.sync_class)
    }
}

pub fn parse_sync_class(value: &str) -> Option<SyncClass> {
    match value.to_ascii_lowercase().as_str() {
        "urgent" => Some(SyncClass::Urgent),
        "high" => Some(SyncClass::High),
        "normal" => Some(SyncClass::Normal),
        "low" => Some(SyncClass::Low),
        "hold" => Some(SyncClass::Hold),
        _ => None,
    }
}
