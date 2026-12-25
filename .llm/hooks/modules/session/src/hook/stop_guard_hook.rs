use crate::model::{TurnEnd, TurnRequest};
use crate::usecase::CheckTurnEndUseCase;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) struct StopGuardHook {
    check_turn_end_use_case: CheckTurnEndUseCase,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl StopGuardHook {
    pub(crate) fn new(
        check_turn_end_use_case: CheckTurnEndUseCase,
        scratch_directory: Arc<dyn ScratchDirectory>,
    ) -> Self {
        Self {
            check_turn_end_use_case,
            scratch_directory,
        }
    }
}

impl Hook for StopGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "stop-guard",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let is_stop = call.is_absent_or("/hook_event_name", "Stop");
        if !is_stop || call.find_text("/agent_id").is_some() {
            return HookOutcome::Pass;
        }
        let Some(session) = call.find_session() else {
            return HookOutcome::Pass;
        };
        let directory = &call.working_directory;
        let Ok(scratch) = self.scratch_directory.open(directory) else {
            return HookOutcome::Pass;
        };
        let last_message = call.find_string("/last_assistant_message");
        let request = TurnRequest {
            scratch,
            session,
            directory: directory.clone(),
            last_message: last_message.map(str::to_owned),
            transcript: call.find_string("/transcript_path").map(PathBuf::from),
        };
        match self.check_turn_end_use_case.invoke(&request) {
            TurnEnd::Allowed => HookOutcome::Pass,
            TurnEnd::Blocked {
                listed_files,
                warning,
            } => {
                let stated = format!(
                    "Uncommitted files from this task: {listed_files}. Commit through pr-creator, or write the reason into {}/no-commit and end the turn.",
                    request.scratch.display()
                );
                let reason = match warning {
                    Some(warning) => format!("{warning}\n{stated}"),
                    None => stated,
                };
                HookOutcome::Block { reason }
            }
            TurnEnd::Failed { reason } => HookOutcome::Failure {
                reason: Some(reason),
            },
        }
    }
}
