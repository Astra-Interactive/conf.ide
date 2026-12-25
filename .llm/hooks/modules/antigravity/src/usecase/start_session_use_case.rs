use crate::api::SiblingRunner;
use crate::model::AgyEvent;
use serde_json::json;
use std::sync::Arc;

pub(crate) struct StartSessionUseCase {
    sibling_runner: Arc<dyn SiblingRunner>,
}

impl StartSessionUseCase {
    pub(crate) fn new(sibling_runner: Arc<dyn SiblingRunner>) -> Self {
        Self { sibling_runner }
    }

    pub(crate) fn invoke(&self, event: &AgyEvent) {
        let payload = json!({
            "hook_event_name": "SessionStart",
            "session_id": event.session_id.0,
            "cwd": event.working_directory,
        });
        let project_directory = Some(event.project_directory.as_str());
        for name in ["generate", "dirty-baseline", "doc-gate"] {
            self.sibling_runner.run(name, &payload, project_directory);
        }
    }
}
