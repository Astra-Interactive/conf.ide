use crate::api::{DirectoryProbe, TranscriptRepository};
use crate::model::{AgyEvent, SessionId, ThreadKind};
use serde_json::Value;
use std::sync::Arc;

pub(crate) struct ReadEventUseCase {
    directory_probe: Arc<dyn DirectoryProbe>,
    transcript_repository: Arc<dyn TranscriptRepository>,
}

impl ReadEventUseCase {
    pub(crate) fn new(
        directory_probe: Arc<dyn DirectoryProbe>,
        transcript_repository: Arc<dyn TranscriptRepository>,
    ) -> Self {
        Self {
            directory_probe,
            transcript_repository,
        }
    }

    fn resolve_thread_kind(&self, payload: &Value) -> ThreadKind {
        let has_parent = payload
            .get("parentConversationId")
            .is_some_and(|parent| match parent {
                Value::Null => false,
                Value::Bool(flag) => *flag,
                Value::Number(number) => number.as_f64() != Some(0.0),
                Value::String(text) => !text.is_empty(),
                Value::Array(items) => !items.is_empty(),
                Value::Object(fields) => !fields.is_empty(),
            });
        if has_parent {
            return ThreadKind::Subagent;
        }
        let transcript = payload.get("transcriptPath").and_then(Value::as_str);
        let stated = transcript.filter(|path| !path.is_empty());
        stated.map_or(ThreadKind::Main, |path| {
            self.transcript_repository.load_thread_kind(path)
        })
    }

    pub(crate) fn invoke(&self, payload: &Value) -> AgyEvent {
        let session_id = payload.get("conversationId").and_then(Value::as_str);
        let workspaces = payload.get("workspacePaths").and_then(Value::as_array);
        let working_directory = payload
            .get("cwd")
            .into_iter()
            .chain(workspaces.into_iter().flatten())
            .filter_map(Value::as_str)
            .find(|directory| self.directory_probe.is_directory(directory))
            .unwrap_or(".");
        let first_workspace = workspaces.and_then(|paths| paths.first());
        let project_directory = first_workspace.and_then(Value::as_str);
        AgyEvent {
            payload: payload.clone(),
            session_id: SessionId(session_id.unwrap_or_default().to_owned()),
            working_directory: working_directory.to_owned(),
            project_directory: project_directory.unwrap_or(working_directory).to_owned(),
            thread: self.resolve_thread_kind(payload),
        }
    }
}
