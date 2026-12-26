use crate::api::SessionMarkerRepository;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::sync::Arc;

pub(crate) struct TurnResetHook {
    marker_repository: Arc<dyn SessionMarkerRepository>,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl TurnResetHook {
    pub(crate) fn new(
        marker_repository: Arc<dyn SessionMarkerRepository>,
        scratch_directory: Arc<dyn ScratchDirectory>,
    ) -> Self {
        Self {
            marker_repository,
            scratch_directory,
        }
    }
}

impl Hook for TurnResetHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "turn-reset",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        if !call.is_absent_or("/hook_event_name", "UserPromptSubmit") {
            return HookOutcome::Pass;
        }
        let Some(session) = call.find_session() else {
            return HookOutcome::Pass;
        };
        let prompt = call.find_text("/prompt");
        if prompt.is_some_and(|text| text.contains("Uncommitted files from this task:")) {
            return HookOutcome::Pass;
        }
        let Ok(scratch) = self.scratch_directory.open(&call.working_directory) else {
            return HookOutcome::Pass;
        };
        let deleted = self
            .marker_repository
            .delete_turn_markers(&scratch, &session);
        match deleted {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
