use crate::usecase::RecordDirtyBaselineUseCase;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::sync::Arc;

pub(crate) struct DirtyBaselineHook {
    record_dirty_baseline_use_case: RecordDirtyBaselineUseCase,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl DirtyBaselineHook {
    pub(crate) fn new(
        record_dirty_baseline_use_case: RecordDirtyBaselineUseCase,
        scratch_directory: Arc<dyn ScratchDirectory>,
    ) -> Self {
        Self {
            record_dirty_baseline_use_case,
            scratch_directory,
        }
    }
}

impl Hook for DirtyBaselineHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "dirty-baseline",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        if !call.is_absent_or("/hook_event_name", "SessionStart") {
            return HookOutcome::Pass;
        }
        let Some(session) = call.find_session() else {
            return HookOutcome::Pass;
        };
        let directory = &call.working_directory;
        let Ok(scratch) = self.scratch_directory.open(directory) else {
            return HookOutcome::Pass;
        };
        let recorded = self
            .record_dirty_baseline_use_case
            .invoke(&scratch, &session, directory);
        match recorded {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
