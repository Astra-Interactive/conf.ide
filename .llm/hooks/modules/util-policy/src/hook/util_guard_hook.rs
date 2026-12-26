use crate::usecase::CheckUtilFilesUseCase;
use crate::util::{collect_edit_targets, format_util_warning};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};

pub(crate) struct UtilGuardHook {
    check_util_files_use_case: CheckUtilFilesUseCase,
}

impl UtilGuardHook {
    pub(crate) fn new(check_util_files_use_case: CheckUtilFilesUseCase) -> Self {
        Self {
            check_util_files_use_case,
        }
    }
}

impl Hook for UtilGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "util-guard",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let targets = collect_edit_targets(
            call.find_string("/tool_name"),
            call.payload.get("tool_input"),
        );
        let findings = self
            .check_util_files_use_case
            .invoke(&call.working_directory, &targets);
        if findings.is_empty() {
            return HookOutcome::Pass;
        }
        HookOutcome::Context {
            event_name: "PostToolUse".to_owned(),
            text: format_util_warning(&findings),
        }
    }
}
