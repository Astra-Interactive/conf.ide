use crate::caller::model::CallerIdentity;
use crate::gh::usecase::InspectGhUseCase;
use crate::git::usecase::{
    InspectCommitUseCase, InspectGitUseCase, InspectOwnershipUseCase, InspectPushUseCase,
};
use crate::model::{Denial, Inspection, Script};
use crate::shell::expander::ScriptExpander;
use crate::shell::util::format_argument_list;
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use serde_json::Value;

pub(crate) struct GitGuardHook {
    process_directory: String,
    script_expander: ScriptExpander,
    inspect_git_use_case: InspectGitUseCase,
    inspect_gh_use_case: InspectGhUseCase,
    inspect_commit_use_case: InspectCommitUseCase,
    inspect_push_use_case: InspectPushUseCase,
    inspect_ownership_use_case: InspectOwnershipUseCase,
}

impl GitGuardHook {
    pub(crate) fn new(
        process_directory: String,
        script_expander: ScriptExpander,
        inspect_git_use_case: InspectGitUseCase,
        inspect_gh_use_case: InspectGhUseCase,
        inspect_commit_use_case: InspectCommitUseCase,
        inspect_push_use_case: InspectPushUseCase,
        inspect_ownership_use_case: InspectOwnershipUseCase,
    ) -> Self {
        Self {
            process_directory,
            script_expander,
            inspect_git_use_case,
            inspect_gh_use_case,
            inspect_commit_use_case,
            inspect_push_use_case,
            inspect_ownership_use_case,
        }
    }

    fn find_command(call: &HookCall) -> Option<String> {
        let is_shell_call = call.is_absent_or("/hook_event_name", "PreToolUse")
            && call.is_absent_or("/tool_name", "Bash");
        if !is_shell_call {
            return None;
        }
        let text = call.find_text("/tool_input/command").unwrap_or_default();
        if !text.contains("git") && !text.contains("gh") {
            return None;
        }
        match call.payload.pointer("/tool_input/command")? {
            Value::String(command) => Some(command.clone()),
            Value::Array(arguments) => Some(format_argument_list(arguments)),
            _ => None,
        }
    }

    fn follow(
        &self,
        inspection: &Inspection,
        command: &str,
        identity: &CallerIdentity,
    ) -> Result<Vec<Inspection>, Denial> {
        match inspection {
            Inspection::Script(script) => self.script_expander.expand_script(script, command),
            Inspection::Command(invocation) => {
                self.script_expander.expand_command(invocation, command)
            }
            Inspection::Git(invocation) => self.inspect_git_use_case.invoke(invocation, command),
            Inspection::Gh(invocation) => self.inspect_gh_use_case.invoke(invocation, command),
            Inspection::Commit(request) => self
                .inspect_commit_use_case
                .invoke(request, command, identity)
                .map(|()| Vec::new()),
            Inspection::Push(request) => self
                .inspect_push_use_case
                .invoke(request, command, identity),
            Inspection::Ownership(request) => self
                .inspect_ownership_use_case
                .invoke(request, command)
                .map(|()| Vec::new()),
        }
    }

    fn inspect(
        &self,
        script: Script,
        command: &str,
        identity: &CallerIdentity,
    ) -> Result<(), Denial> {
        let mut pending = vec![Inspection::Script(script)];
        while let Some(inspection) = pending.pop() {
            let found = self.follow(&inspection, command, identity)?;
            pending.extend(found.into_iter().rev());
        }
        Ok(())
    }
}

impl Hook for GitGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "git-guard",
            failure_policy: FailurePolicy::Block,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        let Some(command) = Self::find_command(call) else {
            return HookOutcome::Pass;
        };
        let directory = call
            .find_string("/cwd")
            .map_or_else(|| self.process_directory.clone(), str::to_owned);
        let agent_type = call.find_string("/agent_type");
        let identity = CallerIdentity {
            agent_type: agent_type
                .filter(|agent| !agent.is_empty())
                .map(str::to_owned),
            directory: call.working_directory.clone(),
            session: call.find_session().map(|session| session.to_string()),
        };
        let script = Script {
            text: command.clone(),
            directory,
            level: 0,
        };
        match self.inspect(script, &command, &identity) {
            Ok(()) => HookOutcome::Pass,
            Err(denial) => HookOutcome::Block {
                reason: denial.to_message(),
            },
        }
    }
}
