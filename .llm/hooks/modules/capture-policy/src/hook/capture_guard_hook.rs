use crate::util::find_capture_refusal;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};

pub(crate) struct CaptureGuardHook;

impl Hook for CaptureGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "capture-guard",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let command = call.find_text("/tool_input/command");
        match command.as_deref().and_then(find_capture_refusal) {
            Some(reason) => HookOutcome::Block {
                reason: reason.to_owned(),
            },
            None => HookOutcome::Pass,
        }
    }
}
