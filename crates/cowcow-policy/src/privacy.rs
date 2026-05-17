use cowcow_core::Sample;

pub fn privacy_blocks_upload(sample: &Sample) -> bool {
    sample.privacy_status == "unsafe" || sample.metadata.consent_status == "missing"
}
