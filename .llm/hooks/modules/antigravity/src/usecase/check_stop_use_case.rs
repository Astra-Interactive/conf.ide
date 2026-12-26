use crate::api::{SiblingRunner, TranscriptRepository};
use crate::model::{AgyEvent, AgyReply, SiblingRun, ThreadKind};
use crate::util::StrExt;
use serde_json::{Value, json};
use std::sync::Arc;

pub(crate) struct CheckStopUseCase {
    sibling_runner: Arc<dyn SiblingRunner>,
    transcript_repository: Arc<dyn TranscriptRepository>,
}

impl CheckStopUseCase {
    pub(crate) fn new(
        sibling_runner: Arc<dyn SiblingRunner>,
        transcript_repository: Arc<dyn TranscriptRepository>,
    ) -> Self {
        Self {
            sibling_runner,
            transcript_repository,
        }
    }

    pub(crate) fn invoke(&self, event: &AgyEvent) -> AgyReply {
        let find_text = |name: &str| {
            let text = event.payload.get(name).and_then(Value::as_str);
            text.filter(|text| !text.is_empty())
        };
        let reason = find_text("terminationReason");
        let is_interrupted = reason.is_some_and(|reason| reason != "NO_TOOL_CALL");
        let is_continuation = event.payload.get("continuationActive") == Some(&Value::Bool(true));
        let is_subagent = event.thread == ThreadKind::Subagent;
        if is_subagent || is_interrupted || is_continuation {
            return AgyReply::Empty;
        }
        let message = find_text("finalModelOutput")
            .map(str::to_owned)
            .or_else(|| {
                let transcript = find_text("transcriptPath")?;
                self.transcript_repository.find_last_response(transcript)
            });
        let mut payload = json!({
            "hook_event_name": "Stop",
            "session_id": event.session_id.0,
            "cwd": event.working_directory,
        });
        if let Some(message) = message {
            payload["last_assistant_message"] = message.into();
        }
        let run = self.sibling_runner.run("stop-guard", &payload, None);
        let SiblingRun::Finished(output) = run else {
            return AgyReply::Empty;
        };
        if output.exit_code != Some(2) {
            return AgyReply::Empty;
        }
        let stated = output.stderr.trim_unicode();
        let reason = if stated.is_empty() {
            "Uncommitted files from this task."
        } else {
            stated
        };
        AgyReply::Continue {
            reason: reason.to_owned(),
        }
    }
}
