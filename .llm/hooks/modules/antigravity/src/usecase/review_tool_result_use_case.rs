use crate::api::{NoteRepository, SiblingRunner};
use crate::model::{AgyEvent, AgyReply, NoteError, SiblingRun, ToolCall};
use crate::util::{build_comment_payload, find_tool_call};
use conf_hooks_core::model::SafeId;
use conf_hooks_core::scratch::api::ScratchDirectory;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

pub(crate) struct ReviewToolResultUseCase {
    sibling_runner: Arc<dyn SiblingRunner>,
    note_repository: Arc<dyn NoteRepository>,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl ReviewToolResultUseCase {
    pub(crate) fn new(
        sibling_runner: Arc<dyn SiblingRunner>,
        note_repository: Arc<dyn NoteRepository>,
        scratch_directory: Arc<dyn ScratchDirectory>,
    ) -> Self {
        Self {
            sibling_runner,
            note_repository,
            scratch_directory,
        }
    }

    fn record_read(&self, event: &AgyEvent, tool_call: &ToolCall) -> AgyReply {
        let path = tool_call.arguments.get("Path").and_then(Value::as_str);
        let Some(path) = path.filter(|path| !path.is_empty()) else {
            return AgyReply::Empty;
        };
        let payload = json!({
            "hook_event_name": "PostToolUse",
            "tool_name": "Read",
            "session_id": event.session_id.0,
            "cwd": event.working_directory,
            "tool_input": {"file_path": path},
        });
        let project_directory = Some(event.project_directory.as_str());
        self.sibling_runner
            .run("doc-gate", &payload, project_directory);
        AgyReply::Empty
    }

    fn find_guard_context(
        &self,
        guard_name: &str,
        payload: &Value,
        event: &AgyEvent,
    ) -> Option<String> {
        let project_directory = Some(event.project_directory.as_str());
        let run = self
            .sibling_runner
            .run(guard_name, payload, project_directory);
        let SiblingRun::Finished(output) = run else {
            return None;
        };
        let report: Value = serde_json::from_str(&output.stdout).ok()?;
        let context = report.pointer("/hookSpecificOutput/additionalContext")?;
        let text = context.as_str()?;
        (!text.is_empty()).then(|| text.to_owned())
    }

    fn keep_edit_notes(
        &self,
        event: &AgyEvent,
        tool_call: &ToolCall,
    ) -> Result<AgyReply, NoteError> {
        let Some(payload) = build_comment_payload(tool_call, event) else {
            return Ok(AgyReply::Empty);
        };
        let comment_context = self.find_guard_context("comment-guard", &payload, event);
        let util_context = self.find_guard_context("util-guard", &payload, event);
        if comment_context.is_none() && util_context.is_none() {
            return Ok(AgyReply::Empty);
        }
        let directory = Path::new(&event.working_directory);
        let Ok(scratch) = self.scratch_directory.open(directory) else {
            return Ok(AgyReply::Empty);
        };
        if event.session_id.0.is_empty() {
            return Ok(AgyReply::Empty);
        }
        let session = SafeId::from(event.session_id.0.as_str());
        if let Some(context) = comment_context {
            self.note_repository
                .add_comment_note(&scratch, &session, &context)?;
        }
        if let Some(context) = util_context {
            let file_path = tool_call
                .arguments
                .get("Path")
                .and_then(Value::as_str)
                .unwrap_or_default();
            self.note_repository
                .add_util_note(&scratch, &session, file_path, &context)?;
        }
        Ok(AgyReply::Empty)
    }

    pub(crate) fn invoke(&self, event: &AgyEvent) -> Result<AgyReply, NoteError> {
        let Some(tool_call) = find_tool_call(&event.payload) else {
            return Ok(AgyReply::Empty);
        };
        match tool_call.name.as_str() {
            "read_file" => Ok(self.record_read(event, &tool_call)),
            "write_file" | "edit_file" => self.keep_edit_notes(event, &tool_call),
            _ => Ok(AgyReply::Empty),
        }
    }
}
