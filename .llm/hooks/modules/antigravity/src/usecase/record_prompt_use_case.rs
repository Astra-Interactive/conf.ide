use crate::api::{NoteRepository, SiblingRunner};
use crate::model::{AgyEvent, AgyReply, NoteError};
use conf_hooks_core::model::SafeId;
use conf_hooks_core::scratch::api::ScratchDirectory;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

pub(crate) struct RecordPromptUseCase {
    sibling_runner: Arc<dyn SiblingRunner>,
    note_repository: Arc<dyn NoteRepository>,
    scratch_directory: Arc<dyn ScratchDirectory>,
}

impl RecordPromptUseCase {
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

    fn start_turn_on_new_prompt(
        &self,
        event: &AgyEvent,
        scratch: &Path,
        session: &SafeId,
    ) -> Result<(), NoteError> {
        let last_input = event.payload.get("lastUserInput").and_then(Value::as_str);
        let Some(prompt) = last_input.filter(|prompt| !prompt.is_empty()) else {
            return Ok(());
        };
        let is_first_invocation = event
            .payload
            .get("invocationNum")
            .is_some_and(|number| number.as_f64() == Some(0.0) || number.as_bool() == Some(false));
        if !is_first_invocation && self.note_repository.has_prompt(scratch, session, prompt) {
            return Ok(());
        }
        let saved = self.note_repository.save_prompt(scratch, session, prompt);
        let payload = json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": event.session_id.0,
            "cwd": event.working_directory,
            "prompt": prompt,
        });
        for name in ["turn-reset", "no-commit-marker"] {
            self.sibling_runner.run(name, &payload, None);
        }
        saved
    }

    fn take_comment_note(&self, scratch: &Path, session: &SafeId) -> Result<AgyReply, NoteError> {
        let Some(note) = self.note_repository.find_comment_note(scratch, session) else {
            return Ok(AgyReply::Empty);
        };
        self.note_repository.delete_comment_note(scratch, session)?;
        if note.is_empty() {
            return Ok(AgyReply::Empty);
        }
        Ok(AgyReply::Inject { note })
    }

    pub(crate) fn invoke(&self, event: &AgyEvent) -> Result<AgyReply, NoteError> {
        let directory = Path::new(&event.working_directory);
        let Ok(scratch) = self.scratch_directory.open(directory) else {
            return Ok(AgyReply::Empty);
        };
        if event.session_id.0.is_empty() {
            return Ok(AgyReply::Empty);
        }
        let session = SafeId::from(event.session_id.0.as_str());
        self.start_turn_on_new_prompt(event, &scratch, &session)?;
        self.take_comment_note(&scratch, &session)
    }
}
