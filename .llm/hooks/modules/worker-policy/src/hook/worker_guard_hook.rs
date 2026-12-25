use crate::model::PieceAction;
use crate::scanner::PieceScanner;
use crate::util::{find_agent_refusal, is_caller_name, is_pre_tool_use, is_starter};
use conf_hooks_core::harness::api::Hook;
use conf_hooks_core::harness::model::{
    FailurePolicy, HookCall, HookInput, HookOutcome, HookProfile,
};
use serde_json::Value;

pub(crate) struct WorkerGuardHook;

impl WorkerGuardHook {
    fn find_command_refusal(command: &str, level: usize) -> Option<&'static str> {
        let text: Vec<char> = command.replace("\\\n", "").chars().collect();
        let Some(pieces) = PieceScanner::new().scan(&text) else {
            return Some(Self::NESTING_REASON);
        };
        for piece in &pieces {
            match piece.inspect(level < Self::MAX_SCRIPT_LEVEL) {
                PieceAction::Allow => {}
                PieceAction::Refuse => return Some(Self::RUNNER_REASON),
                PieceAction::Inspect(scripts) => {
                    let deeper = level + 1;
                    let mut inner = scripts.iter();
                    let refusal = inner.find_map(|text| Self::find_command_refusal(text, deeper));
                    if refusal.is_some() {
                        return refusal;
                    }
                }
            }
        }
        None
    }

    fn find_refusal(call: &HookCall) -> Option<String> {
        if !is_pre_tool_use(call.payload.get("hook_event_name")) {
            return None;
        }
        let agent = call.find_string("/agent_type");
        let caller = agent.filter(|caller| is_caller_name(caller))?;
        let tool_input = call
            .payload
            .get("tool_input")
            .filter(|input| input.is_object())?;
        match call.find_string("/tool_name")? {
            "Agent" => find_agent_refusal(caller, tool_input),
            "Bash" if is_starter(caller) => {
                let command = tool_input.get("command").and_then(Value::as_str)?;
                Self::find_command_refusal(command, 0).map(str::to_owned)
            }
            _ => None,
        }
    }

    const MAX_SCRIPT_LEVEL: usize = 5;
    const RUNNER_REASON: &str = "BLOCKED by worker-guard: send this command to \
        your gradle-check or cargo-check";
    const NESTING_REASON: &str = "BLOCKED by worker-guard: the check failed (RecursionError: maximum recursion depth exceeded while calling a Python object); report it to your parent.";
}

impl Hook for WorkerGuardHook {
    fn build_profile(&self) -> HookProfile {
        HookProfile {
            name: "worker-guard",
            failure_policy: FailurePolicy::Block,
            input: HookInput::Payload,
        }
    }

    fn decide(&self, call: &HookCall) -> HookOutcome {
        match Self::find_refusal(call) {
            Some(reason) => HookOutcome::Block { reason },
            None => HookOutcome::Pass,
        }
    }
}
