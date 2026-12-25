use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};

pub(crate) struct BlockEditsHook;

impl BlockEditsHook {
    const REASON: &str = "BLOCKED: this agent reports, it does not edit. Hand the finding back; another agent applies it.";
}

impl Hook for BlockEditsHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "block-edits",
            failure_policy: FailurePolicy::Block,
            input: HookInput::Nothing,
        }
    }

    fn decide(&self, _call: &HookCall) -> HookOutcome {
        HookOutcome::Block {
            reason: Self::REASON.to_owned(),
        }
    }
}
