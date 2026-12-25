use crate::api::Console;
use crate::reference::usecase::CheckReferencesUseCase;
use crate::util::{format_error_chain, split_root_arguments};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::installation::api::Installation;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) struct CheckReferencesCommand {
    check_references_use_case: CheckReferencesUseCase,
    installation: Arc<dyn Installation>,
    console: Arc<dyn Console>,
}

impl CheckReferencesCommand {
    pub(crate) fn new(
        check_references_use_case: CheckReferencesUseCase,
        installation: Arc<dyn Installation>,
        console: Arc<dyn Console>,
    ) -> Self {
        Self {
            check_references_use_case,
            installation,
            console,
        }
    }
}

impl Hook for CheckReferencesCommand {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "check-refs",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Nothing,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let arguments = split_root_arguments(&call.arguments);
        let Some(root) = arguments
            .root
            .or_else(|| self.installation.find_source_root())
        else {
            return HookOutcome::Failure {
                reason: Some(
                    "check-refs: the binary is not under .llm; pass --root <directory>".to_owned(),
                ),
            };
        };
        let extra_paths: Vec<PathBuf> = arguments.rest.into_iter().map(PathBuf::from).collect();
        let problems = match self.check_references_use_case.invoke(&root, &extra_paths) {
            Ok(problems) => problems,
            Err(error) => {
                return HookOutcome::Failure {
                    reason: Some(format!("check-refs: {}", format_error_chain(&error))),
                };
            }
        };
        if problems.is_empty() {
            return HookOutcome::Pass;
        }
        match self.console.print(&problems.join("\n")) {
            Ok(()) => HookOutcome::Failure { reason: None },
            Err(error) => HookOutcome::Failure {
                reason: Some(format_error_chain(&error)),
            },
        }
    }
}
