use crate::api::SiblingRunner;
use crate::model::{AgyEvent, AgyReply, SiblingOutput, SiblingRun, ThreadKind, ToolCall};
use crate::util::{StrExt, find_tool_call};
use serde_json::{Map, Value, json};
use std::sync::Arc;

pub(crate) struct JudgeToolCallUseCase {
    sibling_runner: Arc<dyn SiblingRunner>,
}

impl JudgeToolCallUseCase {
    pub(crate) fn new(sibling_runner: Arc<dyn SiblingRunner>) -> Self {
        Self { sibling_runner }
    }

    fn deny_failed_check(name: &str, cause: &str) -> Option<String> {
        let is_blocking = Self::BLOCKING_SIBLINGS.contains(&name);
        is_blocking.then(|| {
            format!("BLOCKED by {name}: the check failed ({cause}); report it to your parent.")
        })
    }

    fn find_verdict_denial(name: &str, output: &SiblingOutput) -> Option<String> {
        match output.exit_code {
            Some(0) => None,
            Some(2) => {
                let reason = output.stderr.trim_unicode();
                if reason.is_empty() {
                    return Some(format!("Blocked by {name}"));
                }
                Some(reason.to_owned())
            }
            Some(code) => Self::deny_failed_check(name, &format!("it ended with exit code {code}")),
            None => Self::deny_failed_check(name, "it was killed by a signal"),
        }
    }

    fn find_denial(&self, name: &str, payload: &Value, event: &AgyEvent) -> Option<String> {
        let project_directory = Some(event.project_directory.as_str());
        match self.sibling_runner.run(name, payload, project_directory) {
            SiblingRun::Finished(output) => Self::find_verdict_denial(name, &output),
            SiblingRun::Failed { cause } => Self::deny_failed_check(name, &cause),
        }
    }

    fn find_delegation_denial(
        &self,
        event: &AgyEvent,
        tool_call: &ToolCall,
        agent_name: &str,
    ) -> Option<String> {
        let find_argument = |name: &str| tool_call.arguments.get(name).and_then(Value::as_str);
        let mut tool_input = Map::new();
        if let Some(subagent_type) = find_argument("TypeName") {
            tool_input.insert("subagent_type".to_owned(), subagent_type.into());
        }
        let model = find_argument("Model").filter(|model| !matches!(*model, "" | "inherit"));
        if let Some(model) = model {
            tool_input.insert("model".to_owned(), model.into());
        }
        let payload = json!({
            "hook_event_name": "PreToolUse",
            "tool_name": "Agent",
            "agent_type": agent_name,
            "session_id": event.session_id.0,
            "cwd": event.working_directory,
            "tool_input": tool_input,
        });
        self.find_denial("worker-guard", &payload, event)
    }

    fn find_command_denial(&self, event: &AgyEvent, tool_call: &ToolCall) -> Option<String> {
        let argument = tool_call.arguments.get("CommandLine")?;
        let command = argument.as_str()?;
        if command.is_empty() {
            return None;
        }
        let agent_name = event.payload.get("agentName").and_then(Value::as_str);
        let stated_name = agent_name.filter(|name| !name.is_empty());
        let worker_name = stated_name.filter(|_| event.thread != ThreadKind::Main);
        let build_payload = |agent_type: Option<&str>| {
            let mut payload = json!({
                "hook_event_name": "PreToolUse",
                "tool_name": "Bash",
                "session_id": event.session_id.0,
                "cwd": event.working_directory,
                "tool_input": {"command": command},
            });
            if let Some(agent_type) = agent_type {
                payload["agent_type"] = agent_type.into();
            }
            payload
        };
        let is_subagent = event.thread == ThreadKind::Subagent;
        let git_agent = is_subagent.then(|| stated_name.unwrap_or("pr-creator"));
        let git_payload = build_payload(git_agent);
        let denial = ["capture-guard", "git-guard"]
            .into_iter()
            .find_map(|name| self.find_denial(name, &git_payload, event));
        denial.or_else(|| {
            let worker_payload = build_payload(Some(worker_name?));
            self.find_denial("worker-guard", &worker_payload, event)
        })
    }

    fn find_write_denial(&self, event: &AgyEvent, tool_call: &ToolCall) -> Option<String> {
        let argument = tool_call.arguments.get("Path")?;
        let path = argument.as_str()?;
        if path.is_empty() {
            return None;
        }
        let payload = json!({
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "session_id": event.session_id.0,
            "cwd": event.working_directory,
            "tool_input": {"file_path": path},
        });
        self.find_denial("doc-gate", &payload, event)
    }

    pub(crate) fn invoke(&self, event: &AgyEvent) -> AgyReply {
        let Some(tool_call) = find_tool_call(&event.payload) else {
            return AgyReply::Allow;
        };
        let agent_name = event.payload.get("agentName").and_then(Value::as_str);
        let denial = match tool_call.name.as_str() {
            "ask_question" => {
                let payload = json!({
                    "hook_event_name": "PreToolUse",
                    "tool_name": "AskUserQuestion",
                    "session_id": event.session_id.0,
                    "cwd": event.working_directory,
                    "tool_input": tool_call.arguments,
                });
                let project_directory = Some(event.project_directory.as_str());
                self.sibling_runner
                    .run("asked-marker", &payload, project_directory);
                None
            }
            "invoke_subagent" => agent_name
                .filter(|name| event.thread != ThreadKind::Main && !name.is_empty())
                .and_then(|name| self.find_delegation_denial(event, &tool_call, name)),
            "run_command" => self.find_command_denial(event, &tool_call),
            "write_file" => self.find_write_denial(event, &tool_call),
            _ => None,
        };
        denial.map_or(AgyReply::Allow, |reason| AgyReply::Deny { reason })
    }

    const BLOCKING_SIBLINGS: [&str; 2] = ["git-guard", "worker-guard"];
}
