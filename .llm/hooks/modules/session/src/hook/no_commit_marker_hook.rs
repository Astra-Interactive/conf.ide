use crate::usecase::RecordCommitVerdictUseCase;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::sync::Arc;

pub(crate) struct NoCommitMarkerHook {
    record_commit_verdict_use_case: RecordCommitVerdictUseCase,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl NoCommitMarkerHook {
    pub(crate) fn new(
        record_commit_verdict_use_case: RecordCommitVerdictUseCase,
        scratch_directory: Arc<dyn ScratchDirectory>,
    ) -> Self {
        Self {
            record_commit_verdict_use_case,
            scratch_directory,
        }
    }
}

impl Hook for NoCommitMarkerHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "no-commit-marker",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        if !call.is_absent_or("/hook_event_name", "UserPromptSubmit") {
            return HookOutcome::Pass;
        }
        let Ok(scratch) = self.scratch_directory.open(&call.working_directory) else {
            return HookOutcome::Pass;
        };
        let Some(prompt) = call.find_string("/prompt") else {
            return HookOutcome::Pass;
        };
        match self.record_commit_verdict_use_case.invoke(&scratch, prompt) {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
