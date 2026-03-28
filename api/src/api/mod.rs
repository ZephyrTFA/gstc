pub mod port;

use crate::model::dock::DockingEventModel;

pub fn is_docking_event_suspicious(_event: &DockingEventModel) -> bool {
    false
}
