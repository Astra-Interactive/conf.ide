use crate::api::SessionMarkerRepository;
use conf_hooks_core::clock::api::Clock;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use conf_hooks_core::model::SafeId;
use conf_hooks_core::scratch::api::ScratchDirectory;
use std::sync::Arc;

pub(crate) struct PrCreatorWindowHook {
    marker_repository: Arc<dyn SessionMarkerRepository>,
    scratch_directory: Arc<dyn ScratchDirectory>,
    clock: Arc<dyn Clock>,
}

impl PrCreatorWindowHook {
    pub(crate) fn new(
        marker_repository: Arc<dyn SessionMarkerRepository>,
        scratch_directory: Arc<dyn ScratchDirectory>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            marker_repository,
            scratch_directory,
            clock,
        }
    }
}

impl Hook for PrCreatorWindowHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "pr-creator-window",
            failure_policy: FailurePolicy::Pass,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let is_start = match call.find_text("/hook_event_name").as_deref() {
            Some("SubagentStart") => true,
            Some("SubagentStop") => false,
            Some(_) | None => return HookOutcome::Pass,
        };
        let Some(agent_type) = call.find_text("/agent_type") else {
            return HookOutcome::Pass;
        };
        let Some(session) = call.find_session() else {
            return HookOutcome::Pass;
        };
        let Ok(scratch) = self.scratch_directory.open(&call.working_directory) else {
            return HookOutcome::Pass;
        };
        let agent = SafeId::from(agent_type.as_str());
        let changed = if is_start {
            let moment = self.clock.now();
            self.marker_repository
                .open_window(&scratch, &agent, &session, moment)
        } else {
            self.marker_repository
                .close_window(&scratch, &agent, &session)
        };
        match changed {
            Ok(()) => HookOutcome::Pass,
            Err(error) => HookOutcome::Failure {
                reason: Some(error.to_string()),
            },
        }
    }
}
