use crate::api::SessionMarkerRepository;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::sync::Arc;

pub(crate) struct AskedMarkerHook {
    marker_repository: Arc<dyn SessionMarkerRepository>,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl AskedMarkerHook {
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

impl Hook for AskedMarkerHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "asked-marker",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let is_before_tool = call.is_absent_or("/hook_event_name", "PreToolUse");
        let is_question = call.is_absent_or("/tool_name", "AskUserQuestion");
        if !is_before_tool || !is_question {
            return HookOutcome::Pass;
        }
        let Some(session) = call.find_session() else {
            return HookOutcome::Pass;
        };
        let Ok(scratch) = self.scratch_directory.open(&call.working_directory) else {
            return HookOutcome::Pass;
        };
        match self.marker_repository.save_asked(&scratch, &session) {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
