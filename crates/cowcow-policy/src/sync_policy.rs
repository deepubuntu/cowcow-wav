use cowcow_core::SyncClass;

pub fn priority_rank(sync_class: &SyncClass) -> u8 {
    match sync_class {
        SyncClass::Urgent => 0,
        SyncClass::High => 1,
        SyncClass::Normal => 2,
        SyncClass::Low => 3,
        SyncClass::Hold => 4,
    }
}
