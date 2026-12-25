use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::scratch::api::ScratchDirectory;
use conf_hooks_core::scratch::model::ScratchError;
use std::path::Path;
use std::sync::Arc;

pub(crate) struct ScratchHook {
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl ScratchHook {
    pub(crate) fn new(scratch_directory: Arc<dyn ScratchDirectory>) -> Self {
        Self { scratch_directory }
    }
}

impl Hook for ScratchHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "scratch",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Nothing,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let argument = call.arguments.first();
        let directory = argument
            .filter(|argument| !argument.is_empty())
            .map_or(call.working_directory.as_path(), Path::new);
        match self.scratch_directory.open(directory) {
            Ok(path) => HookOutcome::Output {
                text: path.display().to_string(),
            },
            Err(ScratchError::Git(_) | ScratchError::OutsideRepository { .. }) => {
                HookOutcome::Failure { reason: None }
            }
            Err(error @ ScratchError::Create { .. }) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
